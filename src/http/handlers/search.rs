use laravel::http::Json;
use laravel::prelude::*;

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub async fn index(Query(query): Query<SearchQuery>) -> laravel::Result<Json<serde_json::Value>> {
    let q = query.q.as_deref().unwrap_or("").trim();
    if q.is_empty() {
        return Ok(Json(serde_json::json!({
            "invoices": [],
            "customers": [],
            "products": [],
        })));
    }

    let pattern = format!("%{q}%");

    let invoice_rows = laravel::db::query!(
        "SELECT i.id, i.number, i.status, c.name AS customer_name
         FROM invoices i
         LEFT JOIN customers c ON c.id = i.customer_id
         WHERE i.number ILIKE {pattern}
            OR c.name ILIKE {pattern}
            OR i.customer_snapshot->>'name' ILIKE {pattern}
         ORDER BY i.id DESC
         LIMIT 5"
    )
    .select()
    .await?;

    let mut invoices = Vec::with_capacity(invoice_rows.len());
    for row in invoice_rows {
        let id = row.try_get::<i64>("id")?;
        let number = row.try_get::<Option<String>>("number")?;
        let status = row.try_get::<String>("status")?;
        let customer_name = row.try_get::<Option<String>>("customer_name")?;
        invoices.push(serde_json::json!({
            "id": id,
            "label": number.unwrap_or_else(|| format!("#{id}")),
            "sub": customer_name.unwrap_or_default(),
            "href": if status == "draft" { format!("/invoices/{id}/edit") } else { format!("/invoices/{id}") },
            "status": status,
        }));
    }

    let customer_rows = laravel::db::query!(
        "SELECT id, name, email, phone
         FROM customers
         WHERE name ILIKE {pattern} OR email ILIKE {pattern} OR phone ILIKE {pattern}
         ORDER BY name
         LIMIT 5"
    )
    .select()
    .await?;

    let mut customers = Vec::with_capacity(customer_rows.len());
    for row in customer_rows {
        let id = row.try_get::<i64>("id")?;
        let name = row.try_get::<String>("name")?;
        let email = row.try_get::<Option<String>>("email")?;
        let phone = row.try_get::<Option<String>>("phone")?;
        customers.push(serde_json::json!({
            "id": id,
            "label": name,
            "sub": email.or(phone).unwrap_or_default(),
            "href": format!("/customers/{id}/edit"),
        }));
    }

    let product_rows = laravel::db::query!(
        "SELECT id, name, sku
         FROM products
         WHERE name ILIKE {pattern} OR sku ILIKE {pattern}
         ORDER BY name
         LIMIT 5"
    )
    .select()
    .await?;

    let mut products = Vec::with_capacity(product_rows.len());
    for row in product_rows {
        let id = row.try_get::<i64>("id")?;
        let name = row.try_get::<String>("name")?;
        let sku = row.try_get::<Option<String>>("sku")?;
        products.push(serde_json::json!({
            "id": id,
            "label": name,
            "sub": sku.unwrap_or_default(),
            "href": format!("/products/{id}/edit"),
        }));
    }

    Ok(Json(serde_json::json!({
        "invoices": invoices,
        "customers": customers,
        "products": products,
    })))
}
