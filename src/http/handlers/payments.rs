use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use crate::billing::actions;
use crate::models::Payment;

#[laravel::query]
pub struct PaymentFilters {
    pub search: Option<String>,
    pub method: Option<String>,
    pub reversed: Option<bool>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReversePayment {
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn index(Query(filters): Query<PaymentFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let method = filters
        .method
        .as_deref()
        .filter(|value| matches!(*value, "cash" | "card" | "bank" | "other"));
    let sort = match filters.sort.as_deref() {
        Some("date" | "amount" | "method" | "reference" | "id") => {
            filters.sort.as_deref().unwrap()
        }
        _ => "date",
    };
    let dir = match filters.dir.as_deref() {
        Some("asc") => "asc",
        _ => "desc",
    };
    let asc = dir == "asc";

    let matching_ids: Option<Vec<i64>> = if let Some(term) = search {
        let pattern = format!("%{term}%");
        let rows = laravel::db::query!(
            "SELECT p.id FROM payments p
             INNER JOIN invoices i ON i.id = p.invoice_id
             LEFT JOIN customers c ON c.id = i.customer_id
             WHERE p.reference ILIKE {pattern}
                OR p.notes ILIKE {pattern}
                OR p.method ILIKE {pattern}
                OR p.reverse_reason ILIKE {pattern}
                OR i.number ILIKE {pattern}
                OR c.name ILIKE {pattern}"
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

    let mut query = Payment::query()
        .with(Payment::invoice)
        .when_some(method, |query, value| query.filter(Payment::method.eq(value)))
        .when_some(filters.reversed, |query, reversed| {
            if reversed {
                query.filter(Payment::reversed_at.is_not_null())
            } else {
                query.filter(Payment::reversed_at.is_null())
            }
        });

    if let Some(ids) = matching_ids {
        if ids.is_empty() {
            query = query.filter(Payment::id.eq(-1i64));
        } else {
            query = query.filter(Payment::id.is_in(ids));
        }
    }

    let query = match (sort, asc) {
        ("amount", true) => query.order_by(Payment::amount),
        ("amount", false) => query.latest(Payment::amount),
        ("method", true) => query.order_by(Payment::method),
        ("method", false) => query.latest(Payment::method),
        ("reference", true) => query.order_by(Payment::reference),
        ("reference", false) => query.latest(Payment::reference),
        ("id", true) => query.order_by(Payment::id),
        ("id", false) => query.latest(Payment::id),
        (_, true) => query.order_by(Payment::date).order_by(Payment::id),
        (_, false) => query.latest(Payment::date).latest(Payment::id),
    };

    let payments = query
        .paginate(25)
        .await?
        .with_query_string()
        .map(|payment| {
            let pay_cur = payment
                .currency
                .as_deref()
                .unwrap_or(&payment.invoice.currency);
            let paid_formatted = if pay_cur != payment.invoice.currency {
                payment.paid_amount.map(|amt| {
                    crate::billing::money::format_with_precision(
                        amt,
                        pay_cur,
                        crate::billing::money::precision(pay_cur),
                        &payment.invoice.seller.format,
                        true,
                    )
                })
            } else {
                None
            };
            serde_json::json!({
                "id": payment.id,
                "invoice_id": payment.invoice_id,
                "invoice_number": payment.invoice.number,
                "amount": payment.amount,
                "amount_formatted": payment.invoice.money(payment.amount),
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
        });

    Ok(inertia::render(
        "payments/Index",
        props! {
            payments => payments,
            filters => serde_json::json!({
                "search": search.unwrap_or_default(),
                "method": method.unwrap_or_default(),
                "reversed": filters.reversed,
                "sort": sort,
                "dir": dir,
            }),
        },
    ))
}

pub async fn reverse(payment: Payment, Valid(form): Valid<ReversePayment>) -> laravel::Result<Redirect> {
    actions::reverse(payment.id, form.reason.trim()).await?;

    Ok(Redirect::back().with("status", lang::get!("Payment reversed.")))
}
