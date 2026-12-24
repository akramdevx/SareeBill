use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::prelude::*;

use crate::billing::actions;
use crate::models::Payment;

#[laravel::query]
pub struct PaymentFilters {
    pub method: Option<String>,
    pub reversed: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReversePayment {
    #[validate(required, max_length(500))]
    pub reason: String,
}

pub async fn index(Query(filters): Query<PaymentFilters>) -> laravel::Result<Page> {
    let method = filters
        .method
        .as_deref()
        .filter(|value| matches!(*value, "cash" | "card" | "bank" | "other"));

    let payments = Payment::query()
        .with(Payment::invoice)
        .when_some(method, |query, value| query.filter(Payment::method.eq(value)))
        .when_some(filters.reversed, |query, reversed| {
            if reversed {
                query.filter(Payment::reversed_at.is_not_null())
            } else {
                query.filter(Payment::reversed_at.is_null())
            }
        })
        .latest(Payment::date)
        .latest(Payment::id)
        .paginate(25)
        .await?
        .with_query_string()
        .map(|payment| {
            serde_json::json!({
                "id": payment.id,
                "invoice_id": payment.invoice_id,
                "invoice_number": payment.invoice.number,
                "amount": payment.amount,
                "amount_formatted": payment.invoice.money(payment.amount),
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
                "method": method.unwrap_or_default(),
                "reversed": filters.reversed,
            }),
        },
    ))
}

pub async fn reverse(
    payment: Payment,
    Valid(form): Valid<ReversePayment>,
) -> laravel::Result<Redirect> {
    actions::reverse(payment.id, form.reason.trim()).await?;

    Ok(Redirect::back().with("status", lang::get!("Payment reversed.")))
}
