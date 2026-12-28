use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::today;

use crate::billing::money;
use crate::models::{Customer, Invoice, Payment, Setting};

#[laravel::query]
pub struct CustomerFilters {
    pub search: Option<String>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CustomerInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(255))]
    pub tax_id: Option<String>,
    #[validate(max_length(2000))]
    pub address: Option<String>,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

#[derive(db::FromRow)]
struct CustomerBalance {
    customer_id: i64,
    currency: String,
    precision: i16,
    outstanding: i64,
}

pub async fn index(Query(filters): Query<CustomerFilters>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let sort = match filters.sort.as_deref() {
        Some("name" | "email" | "phone" | "id") => filters.sort.as_deref().unwrap(),
        _ => "name",
    };
    let dir = match filters.dir.as_deref() {
        Some("desc") => "desc",
        _ => "asc",
    };
    let asc = dir == "asc";

    let matching_ids: Option<Vec<i64>> = if let Some(term) = search {
        let pattern = format!("%{term}%");
        let rows = db::query!(
            "SELECT id FROM customers
             WHERE name ILIKE {pattern}
                OR email ILIKE {pattern}
                OR phone ILIKE {pattern}
                OR tax_id ILIKE {pattern}
                OR address ILIKE {pattern}
                OR notes ILIKE {pattern}"
        )
        .select()
        .await?;
        let mut ids = Vec::with_capacity(rows.len());
        for row in rows {
            ids.push(row.try_get::<i64>("id")?);
        }
        Some(ids)
    } else {
        None
    };

    let mut query = Customer::query();
    if let Some(ids) = matching_ids {
        if ids.is_empty() {
            query = query.filter(Customer::id.eq(-1i64));
        } else {
            query = query.filter(Customer::id.is_in(ids));
        }
    }

    let query = match (sort, asc) {
        ("email", true) => query.order_by(Customer::email),
        ("email", false) => query.latest(Customer::email),
        ("phone", true) => query.order_by(Customer::phone),
        ("phone", false) => query.latest(Customer::phone),
        ("id", true) => query.order_by(Customer::id),
        ("id", false) => query.latest(Customer::id),
        (_, true) => query.order_by(Customer::name),
        (_, false) => query.latest(Customer::name),
    };

    let customers = query.paginate(25).await?.with_query_string();

    let customer_ids: Vec<i64> = customers.items().iter().map(|customer| customer.id).collect();
    let balance_rows: Vec<CustomerBalance> = if customer_ids.is_empty() {
        Vec::new()
    } else {
        db::query!(
            "SELECT invoices.customer_id,
                invoices.currency,
                invoices.precision,
                COALESCE(SUM(invoices.total - COALESCE(receipts.collected, 0)), 0)::bigint AS outstanding
         FROM invoices
         LEFT JOIN LATERAL (
             SELECT SUM(amount) AS collected
             FROM payments
             WHERE invoice_id = invoices.id AND reversed_at IS NULL
         ) receipts ON true
         WHERE invoices.number IS NOT NULL
           AND invoices.cancelled_at IS NULL
           AND invoices.customer_id IN ({...customer_ids})
         GROUP BY invoices.customer_id, invoices.currency, invoices.precision
         ORDER BY invoices.currency"
        )
        .select_as::<CustomerBalance>()
        .await?
    };

    let mut balances: HashMap<i64, Vec<String>> = HashMap::new();
    for row in balance_rows {
        if row.outstanding > 0 {
            balances
                .entry(row.customer_id)
                .or_default()
                .push(money::format_with_precision(
                    row.outstanding,
                    &row.currency,
                    row.precision as u32,
                    &settings.format,
                    true,
                ));
        }
    }

    let items = customers.map(|customer| {
        let outstanding_formatted = match balances.get(&customer.id) {
            Some(parts) if !parts.is_empty() => parts.join(" · "),
            _ => money::format(0, &settings.currency, &settings.format, true),
        };
        serde_json::json!({
            "id": customer.id,
            "name": customer.name,
            "phone": customer.phone,
            "email": customer.email,
            "tax_id": customer.tax_id,
            "outstanding_formatted": outstanding_formatted,
        })
    });

    Ok(inertia::render(
        "customers/Index",
        props! {
            customers => items,
            filters => serde_json::json!({
                "search": search.unwrap_or_default(),
                "sort": sort,
                "dir": dir,
            }),
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("customers/Create", props! {})
}

pub async fn store(Valid(form): Valid<CustomerInput>) -> laravel::Result<Redirect> {
    let customer = create!(Customer {
        name: form.name.trim(),
        phone: clean_opt(form.phone),
        email: clean_opt(form.email),
        tax_id: clean_opt(form.tax_id),
        address: clean_opt(form.address),
        notes: clean_opt(form.notes),
    })
    .await?;

    Ok(Redirect::to(format!("/customers/{}/edit", customer.id)).with("status", lang::get!("Saved.")))
}

pub async fn edit(customer: Customer) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let current_day = today();

    let invoices = Invoice::query()
        .with_sum(Invoice::receipts, Payment::amount)
        .filter(Invoice::customer_id.eq(customer.id))
        .latest(Invoice::issue_date)
        .latest(Invoice::id)
        .get()
        .await?;

    let mut by_currency: std::collections::BTreeMap<String, (u32, i64)> = std::collections::BTreeMap::new();
    for invoice in &invoices {
        let bal = invoice.balance(invoice.collected());
        if bal > 0 {
            let entry = by_currency
                .entry(invoice.currency.clone())
                .or_insert((invoice.precision as u32, 0));
            entry.1 += bal;
        }
    }
    let outstanding_formatted = if by_currency.is_empty() {
        money::format(0, &settings.currency, &settings.format, true)
    } else {
        by_currency
            .into_iter()
            .map(|(code, (prec, amount))| money::format_with_precision(amount, &code, prec, &settings.format, true))
            .collect::<Vec<_>>()
            .join(" · ")
    };

    let history: Vec<_> = invoices
        .iter()
        .map(|invoice| {
            let paid = invoice.collected();
            let balance = invoice.balance(paid);
            serde_json::json!({
                "id": invoice.id,
                "number": invoice.number,
                "issue_date": invoice.issue_date.to_string(),
                "due_date": invoice.due_date.map(|date| date.to_string()),
                "status": invoice.status(paid, current_day).key(),
                "total": invoice.total,
                "balance": balance,
                "formatted_total": invoice.money(invoice.total),
                "formatted_balance": invoice.money(balance),
            })
        })
        .collect();

    Ok(inertia::render(
        "customers/Edit",
        props! {
            customer => customer,
            invoices => history,
            outstanding_formatted => outstanding_formatted,
        },
    ))
}

pub async fn update(mut customer: Customer, Valid(form): Valid<CustomerInput>) -> laravel::Result<Redirect> {
    update!(customer {
        name: form.name.trim(),
        phone: clean_opt(form.phone),
        email: clean_opt(form.email),
        tax_id: clean_opt(form.tax_id),
        address: clean_opt(form.address),
        notes: clean_opt(form.notes),
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
