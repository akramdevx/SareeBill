use laravel::db::Transaction;

// Mirrors InvoiceKit's `2026_12_22_000001_create_ledger` so existing rows can be
// imported without any column change. Money and tax rates are integer minor units.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("name").default("InvoiceKit");
            table.string("logo").nullable();
            table.string("phone").nullable();
            table.string("email").nullable();
            table.string("tax_id").nullable();
            table.text("address").nullable();
            table.text("terms").nullable();
            table.text("footer").nullable();
            table.string("currency").length(3).default("USD");
            table.string("format").default("after");
            table.string("locale").length(2).default("ar");
            table.string("prefix").length(30).default("INV-");
            table.integer("tax_rate").default(0);
            table.big_integer("next_number").default(1);
            table.timestamps();
        })
        .await?;

    tx.query("INSERT INTO settings (name) VALUES ('InvoiceKit')")
        .insert()
        .await?;

    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name").index();
            table.string("phone").nullable();
            table.string("email").nullable();
            table.string("tax_id").nullable();
            table.text("address").nullable();
            table.text("notes").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name").index();
            table.string("sku").nullable().unique();
            table.string("type");
            table.text("description").nullable();
            table.string("unit");
            table.big_integer("price");
            table.boolean("active").default(true).index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.uuid("token").unique();
            table.string("number").nullable().unique();
            table.foreign_id("customer_id")
                .nullable()
                .index()
                .constrained()
                .restrict_on_delete();
            table.json("seller");
            table.json("buyer").nullable();
            table.string("currency").length(3);
            table.small_integer("precision");
            table.date("issue_date").index();
            table.date("due_date").nullable().index();
            table.string("discount_type");
            table.big_integer("subtotal");
            table.big_integer("discount_value");
            table.big_integer("discount");
            table.big_integer("tax_rate");
            table.big_integer("tax");
            table.big_integer("total");
            table.text("notes").nullable();
            table.text("terms").nullable();
            table.timestamp("cancelled_at").nullable().index();
            table.text("cancel_reason").nullable();
            table.integer("revision").default(1);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("invoice_items", |table| {
            table.id();
            table.foreign_id("invoice_id")
                .index()
                .constrained()
                .restrict_on_delete();
            table.foreign_id("product_id")
                .nullable()
                .index()
                .constrained()
                .restrict_on_delete();
            table.text("description");
            table.string("unit").nullable();
            table.big_integer("quantity");
            table.big_integer("price");
            table.big_integer("amount");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("payments", |table| {
            table.id();
            table.uuid("token").unique();
            table.foreign_id("invoice_id")
                .index()
                .constrained()
                .restrict_on_delete();
            table.big_integer("amount");
            table.date("date").index();
            table.string("method");
            table.string("reference").nullable();
            table.text("notes").nullable();
            table.timestamp("reversed_at").nullable();
            table.text("reverse_reason").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
