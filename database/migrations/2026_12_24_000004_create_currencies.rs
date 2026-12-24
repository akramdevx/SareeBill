use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("currencies", |table| {
            table.id();
            table.string("code").length(10).unique();
            table.string("name");
            table.string("symbol").length(16);
            table.small_integer("precision").default(2);
            table.boolean("active").default(true).index();
            table.boolean("is_default").default(false).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("products", |table| {
            table.string("currency").length(10).nullable();
        })
        .await?;

    // Widen currency columns so custom codes up to 10 characters fit cleanly.
    tx.query("ALTER TABLE settings ALTER COLUMN currency TYPE VARCHAR(10)")
        .statement()
        .await?;
    tx.query("ALTER TABLE invoices ALTER COLUMN currency TYPE VARCHAR(10)")
        .statement()
        .await?;

    let defaults: &[(&str, &str, &str, i16)] = &[
        ("YER", "Yemeni Rial", "ر.ي", 0),
        ("SAR", "Saudi Riyal", "ر.س", 2),
        ("USD", "US Dollar", "$", 2),
        ("AED", "UAE Dirham", "د.إ", 2),
        ("EUR", "Euro", "€", 2),
        ("GBP", "British Pound", "£", 2),
        ("EGP", "Egyptian Pound", "ج.م", 2),
        ("JOD", "Jordanian Dinar", "د.أ", 3),
        ("KWD", "Kuwaiti Dinar", "د.ك", 3),
        ("BHD", "Bahraini Dinar", "د.ب", 3),
        ("OMR", "Omani Rial", "ر.ع", 3),
        ("QAR", "Qatari Riyal", "ر.ق", 2),
        ("IQD", "Iraqi Dinar", "د.ع", 3),
        ("TND", "Tunisian Dinar", "د.ت", 3),
        ("MAD", "Moroccan Dirham", "د.م", 2),
        ("JPY", "Japanese Yen", "¥", 0),
        ("CAD", "Canadian Dollar", "CA$", 2),
        ("AUD", "Australian Dollar", "A$", 2),
    ];

    for (code, name, symbol, precision) in defaults {
        tx.query(
            "INSERT INTO currencies (code, name, symbol, precision, active, is_default, created_at, updated_at)
             VALUES ($1, $2, $3, $4, true, false, NOW(), NOW())
             ON CONFLICT (code) DO NOTHING",
        )
        .bind(*code)
        .bind(*name)
        .bind(*symbol)
        .bind(*precision)
        .insert()
        .await?;
    }

    // Mark the current settings currency as the default currency.
    tx.query(
        "UPDATE currencies SET is_default = true
         WHERE code = COALESCE((SELECT currency FROM settings WHERE id = 1), 'USD')",
    )
    .update()
    .await?;

    // Guarantee at least one default currency exists.
    tx.query(
        "UPDATE currencies SET is_default = true
         WHERE code = 'USD'
           AND NOT EXISTS (SELECT 1 FROM currencies WHERE is_default = true)",
    )
    .update()
    .await?;

    Ok(())
}
