use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // 1. Add exchange_rate column to currencies (units of default currency per 1 unit of currency).
    tx.query("ALTER TABLE currencies ADD COLUMN IF NOT EXISTS exchange_rate DOUBLE PRECISION NOT NULL DEFAULT 1")
        .statement()
        .await?;

    // 2. Snapshot exchange_rate on invoices.
    tx.query("ALTER TABLE invoices ADD COLUMN IF NOT EXISTS exchange_rate DOUBLE PRECISION NOT NULL DEFAULT 1")
        .statement()
        .await?;

    // 3. Support paying an invoice in a different currency (paid_amount/currency) while `amount`
    //    remains the settled amount in the invoice's currency.
    tx.query("ALTER TABLE payments ADD COLUMN IF NOT EXISTS currency VARCHAR(10)")
        .statement()
        .await?;
    tx.query("ALTER TABLE payments ADD COLUMN IF NOT EXISTS paid_amount BIGINT")
        .statement()
        .await?;
    tx.query("ALTER TABLE payments ADD COLUMN IF NOT EXISTS exchange_rate DOUBLE PRECISION NOT NULL DEFAULT 1")
        .statement()
        .await?;

    // 4. Exchange rate history log table.
    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.string("from_currency").length(10).index();
            table.string("to_currency").length(10).index();
            table.double("rate");
            table.date("effective_date").index();
            table.text("notes").nullable();
            table.timestamps();
        })
        .await?;

    // 5. Keep only YER, SAR, USD unless another currency is already referenced by invoices/products.
    tx.query(
        "DELETE FROM currencies c
         WHERE c.code NOT IN ('YER', 'SAR', 'USD')
           AND NOT EXISTS (SELECT 1 FROM invoices i WHERE i.currency = c.code)
           AND NOT EXISTS (SELECT 1 FROM products p WHERE p.currency = c.code)",
    )
    .delete()
    .await?;

    // Ensure YER, SAR, USD exist with YER as the default currency.
    let core: &[(&str, &str, &str, i16, f64, bool)] = &[
        ("YER", "Yemeni Rial", "ر.ي", 0, 1.0, true),
        ("SAR", "Saudi Riyal", "ر.س", 2, 140.0, false),
        ("USD", "US Dollar", "$", 2, 530.0, false),
    ];

    for (code, name, symbol, precision, rate, is_default) in core {
        tx.query(
            "INSERT INTO currencies (code, name, symbol, precision, exchange_rate, active, is_default, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, true, $6, NOW(), NOW())
             ON CONFLICT (code) DO UPDATE
             SET exchange_rate = EXCLUDED.exchange_rate,
                 active = true,
                 is_default = EXCLUDED.is_default,
                 updated_at = NOW()",
        )
        .bind(*code)
        .bind(*name)
        .bind(*symbol)
        .bind(*precision)
        .bind(*rate)
        .bind(*is_default)
        .insert()
        .await?;
    }

    tx.query("UPDATE currencies SET is_default = false WHERE code <> 'YER' AND is_default = true")
        .update()
        .await?;
    tx.query("UPDATE settings SET currency = 'YER', updated_at = NOW() WHERE id = 1")
        .update()
        .await?;

    // Seed initial historical exchange rates.
    tx.query(
        "INSERT INTO exchange_rates (from_currency, to_currency, rate, effective_date, notes, created_at, updated_at)
         VALUES
            ('SAR', 'YER', 140.0, CURRENT_DATE, 'Initial rate', NOW(), NOW()),
            ('USD', 'YER', 530.0, CURRENT_DATE, 'Initial rate', NOW(), NOW())",
    )
    .insert()
    .await?;

    Ok(())
}
