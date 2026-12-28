use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{civil::Date, today};

use crate::billing::actions::{self, InvoiceData};
use crate::billing::calculator::Item;
use crate::billing::money;
use crate::models::{Currency, Customer, Invoice, Payment, Product, Setting};

#[laravel::query]
pub struct InvoiceFilters {
    pub status: Option<String>,
    pub customer_id: Option<i64>,
    pub currency: Option<String>,
    pub search: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[laravel::query]
pub struct CustomerLookup {
    pub q: Option<String>,
}

pub async fn customers(
    Authenticated(user): Authenticated<crate::models::User>,
    Query(query): Query<CustomerLookup>,
) -> laravel::Result<laravel::http::Json<Vec<serde_json::Value>>> {
    laravel::abort_unless(
        user.has_permission("view_any_invoice").await?
            || user.has_permission("create_invoice").await?
            || user.has_permission("update_invoice").await?,
        403,
    )?;

    let term = query.q.as_deref().unwrap_or_default().trim();
    let pattern = format!("%{term}%");
    let rows = laravel::db::query!(
        "SELECT * FROM customers
         WHERE {term} = '' OR name ILIKE {pattern} OR email ILIKE {pattern}
            OR phone ILIKE {pattern} OR tax_id ILIKE {pattern}
         ORDER BY name, id LIMIT 30"
    )
    .select_as::<Customer>()
    .await?;
    Ok(laravel::http::Json(rows.into_iter().map(customer_option).collect()))
}

fn customer_option(customer: Customer) -> serde_json::Value {
    serde_json::json!({"id": customer.id, "name": customer.name, "phone": customer.phone})
}

async fn selected_customer(id: Option<i64>) -> laravel::Result<Vec<serde_json::Value>> {
    let Some(id) = id else {
        return Ok(vec![]);
    };
    Ok(Customer::first_where(Customer::id.eq(id))
        .await?
        .into_iter()
        .map(customer_option)
        .collect())
}

#[laravel::input]
pub struct InvoiceItemInput {
    pub product_id: Option<i64>,
    #[validate(required)]
    pub description: String,
    pub unit: Option<String>,
    #[validate(required)]
    pub quantity: String,
    #[validate(required)]
    pub price: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct InvoiceForm {
    pub token: Uuid,
    #[validate(required, max_length(10))]
    pub currency: String,
    pub customer_id: Option<i64>,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    #[validate(max_length(5000))]
    pub notes: Option<String>,
    #[validate(max_length(5000))]
    pub terms: Option<String>,
    pub items: Vec<InvoiceItemInput>,
    #[validate(required)]
    pub discount_type: String,
    #[validate(required)]
    pub discount_value: String,
    #[validate(required)]
    pub tax_rate: String,
    pub revision: Option<i32>,
    #[serde(default)]
    pub issue: bool,
}

impl InvoiceForm {
    fn into_data(self) -> InvoiceData {
        InvoiceData {
            token: self.token,
            currency: self.currency,
            customer_id: self.customer_id,
            issue_date: self.issue_date,
            due_date: self.due_date,
            notes: clean_opt(self.notes),
            terms: clean_opt(self.terms),
            items: self
                .items
                .into_iter()
                .map(|item| Item {
                    product_id: item.product_id,
                    description: item.description,
                    unit: clean_opt(item.unit),
                    quantity: item.quantity,
                    price: item.price,
                })
                .collect(),
            discount_type: self.discount_type,
            discount_value: self.discount_value,
            tax_rate: self.tax_rate,
            revision: self.revision,
        }
    }
}

pub async fn index(Query(filters): Query<InvoiceFilters>) -> laravel::Result<Page> {
    let current_day = today();
    let status = filters.status.as_deref().filter(|value| {
        matches!(
            *value,
            "draft" | "unpaid" | "partial" | "paid" | "overdue" | "cancelled"
        )
    });
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let sort = match filters.sort.as_deref() {
        Some("number" | "issue_date" | "due_date" | "total" | "id") => filters.sort.as_deref().unwrap(),
        _ => "issue_date",
    };
    let dir = match filters.dir.as_deref() {
        Some("asc") => "asc",
        _ => "desc",
    };
    let asc = dir == "asc";

    let query = Invoice::query()
        .with_sum(Invoice::receipts, Payment::amount)
        .when_some(filters.customer_id, |query, id| {
            query.filter(Invoice::customer_id.eq(id))
        })
        .when_some(
            filters.currency.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            |query, code| query.filter(Invoice::currency.eq(code.to_uppercase())),
        )
        .when_some(status, |query, value| match value {
            "draft" => query.filter(Invoice::number.is_null() & Invoice::cancelled_at.is_null()),
            "cancelled" => query.filter(Invoice::cancelled_at.is_not_null()),
            "paid" => query.filter(Invoice::paid_status()),
            "overdue" => query.filter(Invoice::overdue()),
            "unpaid" => query.filter(Invoice::unpaid_status()),
            "partial" => query.filter(Invoice::partial_status()),
            _ => query,
        });

    let query = query.when_some(search, |query, term| {
        let pattern = format!("%{term}%");
        query.filter(laravel::db::raw!(
            "(invoices.number ILIKE {pattern}
              OR invoices.notes ILIKE {pattern}
              OR invoices.terms ILIKE {pattern}
              OR invoices.currency ILIKE {pattern}
              OR invoices.buyer->>'name' ILIKE {pattern}
              OR EXISTS (SELECT 1 FROM customers c WHERE c.id = invoices.customer_id
                  AND (c.name ILIKE {pattern} OR c.email ILIKE {pattern} OR c.phone ILIKE {pattern}))
              OR EXISTS (SELECT 1 FROM invoice_items ii WHERE ii.invoice_id = invoices.id
                  AND ii.description ILIKE {pattern}))"
        ))
    });

    let query = match (sort, asc) {
        ("number", true) => query.order_by(Invoice::number),
        ("number", false) => query.latest(Invoice::number),
        ("due_date", true) => query.order_by(Invoice::due_date),
        ("due_date", false) => query.latest(Invoice::due_date),
        ("total", true) => query.order_by(Invoice::total),
        ("total", false) => query.latest(Invoice::total),
        ("id", true) => query.order_by(Invoice::id),
        ("id", false) => query.latest(Invoice::id),
        (_, true) => query.order_by(Invoice::issue_date).order_by(Invoice::id),
        (_, false) => query.latest(Invoice::issue_date).latest(Invoice::id),
    };

    let invoices = query.paginate(25).await?.with_query_string().map(|invoice| {
        let paid = invoice.collected();
        let balance = invoice.balance(paid);
        serde_json::json!({
            "id": invoice.id,
            "number": invoice.number,
            "customer_id": invoice.customer_id,
            "customer_name": invoice
                .buyer
                .as_ref()
                .map(|buyer| buyer.name.clone())
                .unwrap_or_else(|| lang::get!("Walk-in customer")),
            "issue_date": invoice.issue_date.to_string(),
            "due_date": invoice.due_date.map(|date| date.to_string()),
            "status": invoice.status(paid, current_day).key(),
            "total": invoice.total,
            "paid": paid,
            "balance": balance,
            "formatted_total": invoice.money(invoice.total),
            "formatted_balance": invoice.money(balance),
        })
    });

    let customers = selected_customer(filters.customer_id).await?;
    let currencies = Currency::query().order_by(Currency::code).get().await?;

    Ok(inertia::render(
        "invoices/Index",
        props! {
            invoices => invoices,
            customers => customers,
            currencies => currencies.into_iter().map(|c| serde_json::json!({
                "code": c.code,
                "name": c.name,
                "symbol": c.symbol,
            })).collect::<Vec<_>>(),
            filters => serde_json::json!({
                "status": status.unwrap_or_default(),
                "customer_id": filters.customer_id,
                "currency": filters.currency.unwrap_or_default().to_uppercase(),
                "search": search.unwrap_or_default(),
                "sort": sort,
                "dir": dir,
            }),
        },
    ))
}

#[laravel::query]
pub struct InvoiceCreateQuery {
    pub customer_id: Option<i64>,
}

pub async fn create(Query(query): Query<InvoiceCreateQuery>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let currencies = Currency::active_list().await?;
    let precision = currencies
        .iter()
        .find(|c| c.code == settings.currency)
        .map(|c| c.precision as u32)
        .unwrap_or_else(|| money::precision(&settings.currency));
    let customers = selected_customer(query.customer_id).await?;
    let products = product_options(&settings.currency, &settings.format).await?;

    Ok(inertia::render(
        "invoices/Create",
        props! {
            token => laravel::str::uuid().to_string(),
            currency => settings.currency,
            format => settings.format,
            precision => precision,
            currencies => serialize_currencies(&currencies),
            default_tax_rate => money::trim(settings.tax_rate as i64, 2),
            default_terms => settings.terms,
            default_customer_id => query.customer_id,
            issue_date => today().to_string(),
            customers => customers,
            products => products,
        },
    ))
}

pub async fn store(Valid(form): Valid<InvoiceForm>) -> laravel::Result<Redirect> {
    let issue = form.issue;
    let invoice = actions::save(&form.into_data(), None, issue).await?;

    let target = if invoice.number.is_some() {
        format!("/invoices/{}", invoice.id)
    } else {
        format!("/invoices/{}/edit", invoice.id)
    };
    let message = if invoice.number.is_some() {
        lang::get!("Invoice issued.")
    } else {
        lang::get!("Saved.")
    };

    Ok(Redirect::to(target).with("status", message))
}

pub async fn show(mut invoice: Invoice) -> laravel::Result<Page> {
    invoice.load((Invoice::items, Invoice::payments)).await?;
    let current_day = today();
    let paid = invoice
        .payments
        .iter()
        .filter(|payment| payment.reversed_at.is_none())
        .map(|payment| payment.amount)
        .sum();
    let balance = invoice.balance(paid);
    let precision = invoice.precision as u32;
    let currencies = Currency::active_list().await?;

    Ok(inertia::render(
        "invoices/Show",
        props! {
            invoice => serialize_invoice(&invoice, paid, balance, current_day, precision),
            currencies => serialize_currencies(&currencies),
            payment_token => laravel::str::uuid().to_string(),
            today => current_day.to_string(),
        },
    ))
}

pub async fn edit(mut invoice: Invoice) -> laravel::Result<Response> {
    if invoice.number.is_some() {
        return Ok(Redirect::to(format!("/invoices/{}", invoice.id)).into_response());
    }

    invoice.load(Invoice::items).await?;
    let settings = Setting::current().await?;
    let currencies = Currency::active_list().await?;
    let precision = invoice.precision as u32;
    let customers = selected_customer(invoice.customer_id).await?;
    let products = product_options(&invoice.currency, &invoice.seller.format).await?;

    Ok(inertia::render(
        "invoices/Edit",
        props! {
            invoice => serde_json::json!({
                "id": invoice.id,
                "token": invoice.token.to_string(),
                "currency": invoice.currency,
                "format": invoice.seller.format,
                "precision": precision,
                "customer_id": invoice.customer_id,
                "issue_date": invoice.issue_date.to_string(),
                "due_date": invoice.due_date.map(|date| date.to_string()),
                "discount_type": invoice.discount_type,
                "discount_value": money::trim(
                    invoice.discount_value,
                    if invoice.discount_type == "percent" { 2 } else { precision },
                ),
                "tax_rate": money::trim(invoice.tax_rate, 2),
                "notes": invoice.notes,
                "terms": invoice.terms,
                "revision": invoice.revision,
                "items": invoice.items.iter().map(|item| serde_json::json!({
                    "product_id": item.product_id,
                    "description": item.description,
                    "unit": item.unit,
                    "quantity": money::trim(item.quantity, 3),
                    "price": money::decimal(item.price, precision),
                    "amount": money::decimal(item.amount, precision),
                })).collect::<Vec<_>>(),
            }),
            customers => customers,
            products => products,
            currencies => serialize_currencies(&currencies),
            settings_currency => settings.currency,
        },
    )
    .into_response())
}

pub async fn update(invoice: Invoice, Valid(form): Valid<InvoiceForm>) -> laravel::Result<Redirect> {
    let issue = form.issue;
    let saved = actions::save(&form.into_data(), Some(&invoice), issue).await?;

    let target = if saved.number.is_some() {
        format!("/invoices/{}", saved.id)
    } else {
        format!("/invoices/{}/edit", saved.id)
    };
    let message = if saved.number.is_some() {
        lang::get!("Invoice issued.")
    } else {
        lang::get!("Saved.")
    };

    Ok(Redirect::to(target).with("status", message))
}

async fn product_options(default_currency: &str, format: &str) -> laravel::Result<Vec<serde_json::Value>> {
    let all_currencies = Currency::query().get().await?;
    let precision_map: std::collections::HashMap<String, u32> = all_currencies
        .iter()
        .map(|c| (c.code.clone(), c.precision as u32))
        .collect();
    let products = Product::query()
        .filter(Product::active.eq(true))
        .order_by(Product::name)
        .get()
        .await?;

    Ok(products
        .into_iter()
        .map(|product| {
            let eff_currency = product.currency.as_deref().unwrap_or(default_currency);
            let precision = precision_map
                .get(eff_currency)
                .copied()
                .unwrap_or_else(|| money::precision(eff_currency));
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "sku": product.sku,
                "unit": product.unit,
                "type": product.kind,
                "price": product.price,
                "currency": eff_currency,
                "price_decimal": money::decimal(product.price, precision),
                "price_formatted": money::format_with_precision(product.price, eff_currency, precision, format, true),
            })
        })
        .collect())
}

fn serialize_currencies(currencies: &[Currency]) -> Vec<serde_json::Value> {
    currencies
        .iter()
        .map(|c| {
            serde_json::json!({
                "code": c.code,
                "name": c.name,
                "symbol": c.symbol,
                "precision": c.precision,
                "exchange_rate": c.exchange_rate,
                "is_default": c.is_default,
            })
        })
        .collect()
}

fn serialize_invoice(
    invoice: &Invoice,
    paid: i64,
    balance: i64,
    current_day: Date,
    precision: u32,
) -> serde_json::Value {
    let items: Vec<serde_json::Value> = invoice
        .items
        .iter()
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "product_id": item.product_id,
                "description": item.description,
                "unit": item.unit,
                "quantity": money::trim(item.quantity, 3),
                "price": money::decimal(item.price, precision),
                "amount": money::decimal(item.amount, precision),
                "amount_formatted": invoice.money(item.amount),
            })
        })
        .collect();

    let payments: Vec<serde_json::Value> = invoice
        .payments
        .iter()
        .map(|payment| {
            let pay_cur = payment.currency.as_deref().unwrap_or(&invoice.currency);
            let paid_formatted = if pay_cur != invoice.currency {
                payment.paid_amount.map(|amt| {
                    money::format_with_precision(amt, pay_cur, money::precision(pay_cur), &invoice.seller.format, true)
                })
            } else {
                None
            };
            serde_json::json!({
                "id": payment.id,
                "amount": payment.amount,
                "amount_formatted": invoice.money(payment.amount),
                "currency": pay_cur,
                "paid_amount_formatted": paid_formatted,
                "exchange_rate": payment.exchange_rate,
                "date": payment.date.to_string(),
                "method": payment.method,
                "reference": payment.reference,
                "notes": payment.notes,
                "reversed_at": payment.reversed_at.map(|ts| ts.to_string()),
                "reverse_reason": payment.reverse_reason,
            })
        })
        .collect();

    serde_json::json!({
        "id": invoice.id,
        "number": invoice.number,
        "status": invoice.status(paid, current_day).key(),
        "currency": invoice.currency,
        "precision": precision,
        "exchange_rate": invoice.exchange_rate,
        "seller": invoice.seller,
        "buyer": invoice.buyer,
        "issue_date": invoice.issue_date.to_string(),
        "due_date": invoice.due_date.map(|date| date.to_string()),
        "subtotal": invoice.subtotal,
        "subtotal_formatted": invoice.money(invoice.subtotal),
        "discount_type": invoice.discount_type,
        "discount_value": invoice.discount_value,
        "discount": invoice.discount,
        "discount_formatted": invoice.money(invoice.discount),
        "tax_rate": money::trim(invoice.tax_rate, 2),
        "tax": invoice.tax,
        "tax_formatted": invoice.money(invoice.tax),
        "total": invoice.total,
        "total_formatted": invoice.money(invoice.total),
        "paid": paid,
        "paid_formatted": invoice.money(paid),
        "balance": balance,
        "balance_decimal": money::decimal(balance, precision),
        "balance_formatted": invoice.money(balance),
        "notes": invoice.notes,
        "terms": invoice.terms,
        "cancelled_at": invoice.cancelled_at.map(|ts| ts.to_string()),
        "cancel_reason": invoice.cancel_reason,
        "revision": invoice.revision,
        "items": items,
        "payments": payments,
    })
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
