use laravel::console::{Console, command};
use laravel::db;

#[command("invoice:load-sample")]
pub async fn load_sample(console: &mut Console) -> laravel::Result<u8> {
    if laravel::config().app.env.as_str() != "local" {
        return Err(laravel::Error::msg("Load samples require APP_ENV=local."));
    }

    let mut count = 0;
    for batch in 0..10 {
        let prefix = if batch == 0 {
            "SB-LOAD-".to_owned()
        } else {
            format!("SB-LOAD-{batch}-")
        };
        let marker = format!("{prefix}1");
        let exists = db::query!("SELECT EXISTS (SELECT 1 FROM products WHERE sku = {marker})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if !exists {
            count += insert_batch(&prefix).await?;
        }
    }
    console.info(format!("Inserted {count} load-test records."));
    Ok(0)
}

async fn insert_batch(prefix: &str) -> laravel::Result<i64> {
    let count = db::query!(
        "WITH currency AS MATERIALIZED (
             SELECT code, precision, exchange_rate FROM currencies
             WHERE active ORDER BY is_default DESC, code LIMIT 1
         ), customers_added AS (
             INSERT INTO customers (name, email, created_at, updated_at)
             SELECT 'عميل اختبار ' || n, lower({prefix}::text) || n || '@example.invalid', now(), now()
             FROM generate_series(1, 10000) n CROSS JOIN currency
             RETURNING id, name, email
         ), products_added AS (
             INSERT INTO products (name, sku, type, unit, price, currency, created_at, updated_at)
             SELECT 'منتج اختبار ' || n, {prefix}::text || n, 'product', 'unit',
                    (10 + n % 491) * power(10, precision)::bigint, code, now(), now()
             FROM generate_series(1, 5000) n CROSS JOIN currency
             RETURNING id, name, sku, price, unit
         ), sample AS MATERIALIZED (
             SELECT n, gen_random_uuid() AS token, c.id AS customer_id, c.name AS customer_name,
                    c.email, p.id AS product_id, p.name AS product_name, p.unit, p.price,
                    current_date - (n % 365) AS issued, 1 + n % 4 AS units
             FROM generate_series(1, 35000) n
             JOIN customers_added c ON c.email = lower({prefix}::text) || (1 + (n - 1) % 10000) || '@example.invalid'
             JOIN products_added p ON p.sku = {prefix}::text || (1 + (n - 1) % 5000)
         ), invoices_added AS (
             INSERT INTO invoices (token, number, customer_id, seller, buyer, currency, precision,
                 exchange_rate, issue_date, due_date, discount_type, subtotal, discount_value,
                 discount, tax_rate, tax, total, notes, created_at, updated_at)
             SELECT token, CASE WHEN n <= 32000 THEN {prefix}::text || lpad(n::text, 6, '0') END,
                    customer_id, json_build_object('name', 'SareeBill · اختبار'),
                    json_build_object('name', customer_name, 'email', email), code, precision,
                    exchange_rate, issued, issued + 30, 'fixed', units * price, 0, 0, 0, 0,
                    units * price, 'SB-LOAD', now(), now()
             FROM sample CROSS JOIN currency
             RETURNING id, token, total
         ), items_added AS (
             INSERT INTO invoice_items (invoice_id, product_id, description, unit, quantity, price,
                 amount, created_at, updated_at)
             SELECT i.id, product_id, product_name, unit, units * 1000, price, total, now(), now()
             FROM invoices_added i JOIN sample s USING (token)
             RETURNING id
         ), payments_added AS (
             INSERT INTO payments (token, invoice_id, amount, date, method, reference, created_at, updated_at)
             SELECT gen_random_uuid(), i.id, CASE WHEN n % 3 = 0 THEN total / 2 ELSE total END,
                    least(issued + 7, current_date), CASE WHEN n % 2 = 0 THEN 'cash' ELSE 'bank' END,
                    {prefix}::text || n, now(), now()
             FROM invoices_added i JOIN sample s USING (token) WHERE n <= 15000
             RETURNING id
         )
         SELECT (SELECT count(*) FROM customers_added) + (SELECT count(*) FROM products_added)
              + (SELECT count(*) FROM invoices_added) + (SELECT count(*) FROM items_added)
              + (SELECT count(*) FROM payments_added)"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    if count == 0 {
        return Err(laravel::Error::msg("No active currency found; no records inserted."));
    }

    Ok(count)
}
