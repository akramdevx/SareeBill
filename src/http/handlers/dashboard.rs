use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::time::{ToSpan, civil::Date, today};
use serde::Serialize;

use crate::billing::money;
use crate::models::{Invoice, Payment, Setting};

#[derive(db::FromRow)]
struct DayTotal {
    day: Date,
    amount: i64,
}

#[derive(Serialize)]
struct InvoiceRow {
    id: i64,
    number: Option<String>,
    customer_name: String,
    issue_date: String,
    due_date: Option<String>,
    status: &'static str,
    total: i64,
    paid: i64,
    balance: i64,
    formatted_total: String,
    formatted_balance: String,
}

fn summarize(invoice: &Invoice, current_day: Date) -> InvoiceRow {
    let paid = invoice.collected();
    let balance = invoice.balance(paid);
    let status = invoice.status(paid, current_day).key();
    let customer_name = invoice
        .buyer
        .as_ref()
        .map(|buyer| buyer.name.clone())
        .unwrap_or_else(|| laravel::lang::get!("Walk-in customer"));

    InvoiceRow {
        id: invoice.id,
        number: invoice.number.clone(),
        customer_name,
        issue_date: invoice.issue_date.to_string(),
        due_date: invoice.due_date.map(|date| date.to_string()),
        status,
        total: invoice.total,
        paid,
        balance,
        formatted_total: invoice.money(invoice.total),
        formatted_balance: invoice.money(balance),
    }
}

pub async fn show() -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let current_day = today();
    let month_start = Date::constant(current_day.year(), current_day.month(), 1);
    let tomorrow = current_day + 1.days();
    let fmt = |minor: i64| money::format(minor, &settings.currency, &settings.format, true);

    let today_count = Invoice::query()
        .filter(Invoice::issued() & Invoice::issue_date.eq(current_day))
        .count()
        .await?;
    let today_sales = Invoice::query()
        .filter(Invoice::issued() & Invoice::issue_date.eq(current_day))
        .sum(Invoice::total)
        .await?
        .unwrap_or(0);

    let month_count = Invoice::query()
        .filter(Invoice::issued() & Invoice::issue_date.ge(month_start) & Invoice::issue_date.lt(tomorrow))
        .count()
        .await?;
    let month_sales = Invoice::query()
        .filter(Invoice::issued() & Invoice::issue_date.ge(month_start) & Invoice::issue_date.lt(tomorrow))
        .sum(Invoice::total)
        .await?
        .unwrap_or(0);

    let payment_count = Payment::query()
        .filter(Payment::reversed_at.is_null() & Payment::date.ge(month_start) & Payment::date.lt(tomorrow))
        .count()
        .await?;
    let collected_month = Payment::query()
        .filter(Payment::reversed_at.is_null() & Payment::date.ge(month_start) & Payment::date.lt(tomorrow))
        .sum(Payment::amount)
        .await?
        .unwrap_or(0);

    let total_issued = Invoice::query()
        .filter(Invoice::issued())
        .sum(Invoice::total)
        .await?
        .unwrap_or(0);
    let total_collected = Payment::query()
        .filter(Payment::reversed_at.is_null())
        .sum(Payment::amount)
        .await?
        .unwrap_or(0);
    let outstanding = total_issued - total_collected;

    let overdue_count = Invoice::query()
        .filter(Invoice::overdue())
        .count()
        .await?;

    let trend_start = current_day - 13.days();
    let sales_rows: Vec<DayTotal> = db::query!(
        "SELECT issue_date AS day, COALESCE(SUM(total), 0)::bigint AS amount
         FROM invoices
         WHERE number IS NOT NULL AND cancelled_at IS NULL AND issue_date >= {trend_start} AND issue_date < {tomorrow}
         GROUP BY issue_date"
    )
    .select_as::<DayTotal>()
    .await?;

    let collected_rows: Vec<DayTotal> = db::query!(
        "SELECT date AS day, COALESCE(SUM(amount), 0)::bigint AS amount
         FROM payments
         WHERE reversed_at IS NULL AND date >= {trend_start} AND date < {tomorrow}
         GROUP BY date"
    )
    .select_as::<DayTotal>()
    .await?;

    let sales_map: HashMap<Date, i64> = sales_rows.into_iter().map(|r| (r.day, r.amount)).collect();
    let collected_map: HashMap<Date, i64> =
        collected_rows.into_iter().map(|r| (r.day, r.amount)).collect();
    let precision = money::precision(&settings.currency);
    let factor = 10_i64.pow(precision) as f64;

    let mut trend = Vec::with_capacity(14);
    for offset in 0..14_i64 {
        let day = trend_start + offset.days();
        let sales_minor = sales_map.get(&day).copied().unwrap_or(0);
        let collected_minor = collected_map.get(&day).copied().unwrap_or(0);
        trend.push(serde_json::json!({
            "date": day.to_string(),
            "label": format!("{:02}/{:02}", day.day(), day.month()),
            "sales": sales_minor as f64 / factor,
            "collected": collected_minor as f64 / factor,
            "sales_minor": sales_minor,
            "collected_minor": collected_minor,
        }));
    }

    let overdue_invoices: Vec<InvoiceRow> = Invoice::query()
        .with_sum(Invoice::receipts, Payment::amount)
        .filter(Invoice::overdue())
        .order_by(Invoice::due_date)
        .latest(Invoice::id)
        .limit(10)
        .get()
        .await?
        .iter()
        .map(|invoice| summarize(invoice, current_day))
        .collect();

    let recent_invoices: Vec<InvoiceRow> = Invoice::query()
        .with_sum(Invoice::receipts, Payment::amount)
        .latest(Invoice::issue_date)
        .latest(Invoice::id)
        .limit(10)
        .get()
        .await?
        .iter()
        .map(|invoice| summarize(invoice, current_day))
        .collect();

    Ok(inertia::render(
        "Dashboard",
        props! {
            kpis => serde_json::json!({
                "today_sales": today_sales,
                "today_sales_formatted": fmt(today_sales),
                "today_count": today_count,
                "month_sales": month_sales,
                "month_sales_formatted": fmt(month_sales),
                "month_count": month_count,
                "collected_month": collected_month,
                "collected_month_formatted": fmt(collected_month),
                "payment_count": payment_count,
                "outstanding": outstanding,
                "outstanding_formatted": fmt(outstanding),
                "overdue_count": overdue_count,
            }),
            trend => trend,
            overdue => overdue_invoices,
            recent => recent_invoices,
            currency => settings.currency,
            format => settings.format,
            precision => precision,
        },
    ))
}
