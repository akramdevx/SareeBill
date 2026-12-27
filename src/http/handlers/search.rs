use laravel::http::Json;
use laravel::prelude::*;

use crate::models::User;

#[laravel::query]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<SearchQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    let q = query.q.as_deref().unwrap_or("").trim();
    if q.is_empty() {
        return Ok(Json(serde_json::json!({
            "invoices": [],
            "customers": [],
            "products": [],
            "payments": [],
        })));
    }

    let pattern = format!("%{q}%");

    let mut invoices = Vec::new();
    if user.has_permission("view_any_invoice").await? {
        let invoice_rows = laravel::db::query!(
            "SELECT i.id, i.number, i.status, c.name AS customer_name
             FROM invoices i
             LEFT JOIN customers c ON c.id = i.customer_id
             WHERE i.number ILIKE {pattern}
                OR i.notes ILIKE {pattern}
                OR i.terms ILIKE {pattern}
                OR i.currency ILIKE {pattern}
                OR c.name ILIKE {pattern}
                OR c.email ILIKE {pattern}
                OR c.phone ILIKE {pattern}
                OR i.customer_snapshot->>'name' ILIKE {pattern}
                OR EXISTS (
                    SELECT 1 FROM invoice_items ii
                    WHERE ii.invoice_id = i.id AND ii.description ILIKE {pattern}
                )
             ORDER BY i.id DESC
             LIMIT 5"
        )
        .select()
        .await?;

        invoices.reserve(invoice_rows.len());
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
    }

    let mut customers = Vec::new();
    if user.has_permission("view_any_customer").await? {
        let customer_rows = laravel::db::query!(
            "SELECT id, name, email, phone, tax_id
             FROM customers
             WHERE name ILIKE {pattern}
                OR email ILIKE {pattern}
                OR phone ILIKE {pattern}
                OR tax_id ILIKE {pattern}
                OR address ILIKE {pattern}
                OR notes ILIKE {pattern}
             ORDER BY name
             LIMIT 5"
        )
        .select()
        .await?;

        customers.reserve(customer_rows.len());
        for row in customer_rows {
            let id = row.try_get::<i64>("id")?;
            let name = row.try_get::<String>("name")?;
            let email = row.try_get::<Option<String>>("email")?;
            let phone = row.try_get::<Option<String>>("phone")?;
            let tax_id = row.try_get::<Option<String>>("tax_id")?;
            customers.push(serde_json::json!({
                "id": id,
                "label": name,
                "sub": email.or(phone).or(tax_id).unwrap_or_default(),
                "href": format!("/customers/{id}/edit"),
            }));
        }
    }

    let mut products = Vec::new();
    if user.has_permission("view_any_product").await? {
        let product_rows = laravel::db::query!(
            "SELECT id, name, sku, unit
             FROM products
             WHERE name ILIKE {pattern}
                OR sku ILIKE {pattern}
                OR description ILIKE {pattern}
                OR unit ILIKE {pattern}
                OR type ILIKE {pattern}
             ORDER BY name
             LIMIT 5"
        )
        .select()
        .await?;

        products.reserve(product_rows.len());
        for row in product_rows {
            let id = row.try_get::<i64>("id")?;
            let name = row.try_get::<String>("name")?;
            let sku = row.try_get::<Option<String>>("sku")?;
            let unit = row.try_get::<String>("unit")?;
            products.push(serde_json::json!({
                "id": id,
                "label": name,
                "sub": sku.unwrap_or(unit),
                "href": format!("/products/{id}/edit"),
            }));
        }
    }

    let mut payments = Vec::new();
    if user.has_permission("view_any_payment").await? {
        let payment_rows = laravel::db::query!(
            "SELECT p.id, p.invoice_id, p.method, p.reference, i.number AS invoice_number
             FROM payments p
             INNER JOIN invoices i ON i.id = p.invoice_id
             LEFT JOIN customers c ON c.id = i.customer_id
             WHERE p.reference ILIKE {pattern}
                OR p.notes ILIKE {pattern}
                OR p.method ILIKE {pattern}
                OR p.reverse_reason ILIKE {pattern}
                OR i.number ILIKE {pattern}
                OR c.name ILIKE {pattern}
             ORDER BY p.date DESC, p.id DESC
             LIMIT 5"
        )
        .select()
        .await?;

        payments.reserve(payment_rows.len());
        for row in payment_rows {
            let id = row.try_get::<i64>("id")?;
            let invoice_id = row.try_get::<i64>("invoice_id")?;
            let invoice_number = row.try_get::<Option<String>>("invoice_number")?;
            let method = row.try_get::<String>("method")?;
            let reference = row.try_get::<Option<String>>("reference")?;
            payments.push(serde_json::json!({
                "id": id,
                "label": invoice_number.unwrap_or_else(|| format!("#{invoice_id}")),
                "sub": reference.unwrap_or(method),
                "href": format!("/invoices/{invoice_id}"),
            }));
        }
    }

    Ok(Json(serde_json::json!({
        "invoices": invoices,
        "customers": customers,
        "products": products,
        "payments": payments,
    })))
}
