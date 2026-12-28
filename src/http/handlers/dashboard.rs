use std::collections::{BTreeSet, HashMap};

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{ToSpan, civil::Date, today};
use serde::Serialize;

use crate::billing::money;
use crate::models::{Currency, Invoice, Payment, Setting};

#[laravel::query]
pub struct DashboardQuery {
    pub currency: Option<String>,
}

#[derive(db::FromRow)]
struct DayTotal {
    day: Date,
    amount: i64,
}

#[derive(db::FromRow)]
struct CurrencyRow {
    currency: String,
    precision: i16,
    today_count: i64,
    today_sales: i64,
    month_count: i64,
    month_sales: i64,
    total_issued: i64,
    overdue_count: i64,
}

#[derive(db::FromRow)]
struct PaymentCurrencyRow {
    currency: String,
    month_count: i64,
    month_collected: i64,
    total_collected: i64,
}

#[derive(Serialize)]
struct InvoiceRow {
    id: i64,
    number: Option<String>,
    customer_name: String,
    issue_date: String,
    due_date: Option<String>,
    status: &'static str,
    currency: String,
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
        currency: invoice.currency.clone(),
        total: invoice.total,
        paid,
        balance,
        formatted_total: invoice.money(invoice.total),
        formatted_balance: invoice.money(balance),
    }
}

pub async fn show(Query(query): Query<DashboardQuery>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let all_currencies = Currency::query().order_by(Currency::code).get().await?;
    let precision_map: HashMap<String, u32> = all_currencies
        .iter()
        .map(|c| (c.code.clone(), c.precision as u32))
        .collect();
    let rate_map: HashMap<String, f64> = all_currencies
        .iter()
        .map(|c| (c.code.clone(), c.exchange_rate))
        .collect();
    let default_precision = precision_map
        .get(&settings.currency)
        .copied()
        .unwrap_or_else(|| money::precision(&settings.currency));
    let mut conv_today: i64 = 0;
    let mut conv_month: i64 = 0;
    let mut conv_collected: i64 = 0;
    let mut conv_outstanding: i64 = 0;

    let current_day = today();
    let month_start = Date::constant(current_day.year(), current_day.month(), 1);
    let tomorrow = current_day + 1.days();

    let invoice_rows: Vec<CurrencyRow> = db::query!(
        "SELECT
            i.currency,
            i.precision,
            COUNT(*) FILTER (WHERE i.issue_date = {current_day})::bigint AS today_count,
            COALESCE(SUM(i.total) FILTER (WHERE i.issue_date = {current_day}), 0)::bigint AS today_sales,
            COUNT(*) FILTER (WHERE i.issue_date >= {month_start} AND i.issue_date < {tomorrow})::bigint AS month_count,
            COALESCE(SUM(i.total) FILTER (WHERE i.issue_date >= {month_start} AND i.issue_date < {tomorrow}), 0)::bigint AS month_sales,
            COALESCE(SUM(i.total), 0)::bigint AS total_issued,
            COUNT(*) FILTER (
                WHERE i.due_date < {current_day}
                  AND i.total > COALESCE(receipts.collected, 0)
            )::bigint AS overdue_count
         FROM invoices i
         LEFT JOIN (
             SELECT invoice_id, SUM(amount) AS collected
             FROM payments WHERE reversed_at IS NULL GROUP BY invoice_id
         ) receipts ON receipts.invoice_id = i.id
         WHERE i.number IS NOT NULL AND i.cancelled_at IS NULL
         GROUP BY i.currency, i.precision"
    )
    .select_as::<CurrencyRow>()
    .await?;

    let payment_rows: Vec<PaymentCurrencyRow> = db::query!(
        "SELECT
            i.currency,
            COUNT(*) FILTER (WHERE p.date >= {month_start} AND p.date < {tomorrow})::bigint AS month_count,
            COALESCE(SUM(p.amount) FILTER (WHERE p.date >= {month_start} AND p.date < {tomorrow}), 0)::bigint AS month_collected,
            COALESCE(SUM(p.amount), 0)::bigint AS total_collected
         FROM payments p
         INNER JOIN invoices i ON i.id = p.invoice_id
         WHERE p.reversed_at IS NULL
         GROUP BY i.currency"
    )
    .select_as::<PaymentCurrencyRow>()
    .await?;

    let mut inv_map: HashMap<String, CurrencyRow> = HashMap::new();
    let mut codes: BTreeSet<String> = BTreeSet::new();
    codes.insert(settings.currency.clone());
    for row in invoice_rows {
        codes.insert(row.currency.clone());
        inv_map.insert(row.currency.clone(), row);
    }

    let pay_map: HashMap<String, PaymentCurrencyRow> = payment_rows
        .into_iter()
        .map(|row| (row.currency.clone(), row))
        .collect();

    // Put the default currency first, followed by the rest alphabetically.
    let mut ordered_codes: Vec<String> = vec![settings.currency.clone()];
    for code in codes {
        if code != settings.currency {
            ordered_codes.push(code);
        }
    }

    let selected_currency = query
        .currency
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|code| ordered_codes.contains(code))
        .unwrap_or_else(|| settings.currency.clone());

    let mut currency_totals = Vec::with_capacity(ordered_codes.len());
    let mut active_kpis = serde_json::json!({});
    let mut active_precision = precision_map
        .get(&selected_currency)
        .copied()
        .unwrap_or_else(|| money::precision(&selected_currency));

    for code in &ordered_codes {
        let inv = inv_map.get(code);
        let pay = pay_map.get(code);
        let prec = inv
            .map(|r| r.precision as u32)
            .or_else(|| precision_map.get(code).copied())
            .unwrap_or_else(|| money::precision(code));
        let fmt = |minor: i64| money::format_with_precision(minor, code, prec, &settings.format, true);

        let today_count = inv.map(|r| r.today_count).unwrap_or(0);
        let today_sales = inv.map(|r| r.today_sales).unwrap_or(0);
        let month_count = inv.map(|r| r.month_count).unwrap_or(0);
        let month_sales = inv.map(|r| r.month_sales).unwrap_or(0);
        let total_issued = inv.map(|r| r.total_issued).unwrap_or(0);
        let overdue_count = inv.map(|r| r.overdue_count).unwrap_or(0);
        let payment_count = pay.map(|r| r.month_count).unwrap_or(0);
        let collected_month = pay.map(|r| r.month_collected).unwrap_or(0);
        let total_collected = pay.map(|r| r.total_collected).unwrap_or(0);
        let outstanding = total_issued - total_collected;
        let rate_to_default = rate_map.get(code).copied().unwrap_or(1.0);
        conv_today += money::convert_minor(today_sales, prec, default_precision, rate_to_default).unwrap_or(0);
        conv_month += money::convert_minor(month_sales, prec, default_precision, rate_to_default).unwrap_or(0);
        conv_collected += money::convert_minor(collected_month, prec, default_precision, rate_to_default).unwrap_or(0);
        conv_outstanding += money::convert_minor(outstanding, prec, default_precision, rate_to_default).unwrap_or(0);

        let summary = serde_json::json!({
            "currency": code,
            "precision": prec,
            "is_default": code == &settings.currency,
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
        });

        if code == &selected_currency {
            active_kpis = summary.clone();
            active_precision = prec;
        }
        currency_totals.push(summary);
    }

    let trend_start = current_day - 13.days();
    let sales_rows: Vec<DayTotal> = db::query!(
        "SELECT issue_date AS day, COALESCE(SUM(total), 0)::bigint AS amount
         FROM invoices
         WHERE number IS NOT NULL
           AND cancelled_at IS NULL
           AND currency = {selected_currency}
           AND issue_date >= {trend_start}
           AND issue_date < {tomorrow}
         GROUP BY issue_date"
    )
    .select_as::<DayTotal>()
    .await?;

    let collected_rows: Vec<DayTotal> = db::query!(
        "SELECT p.date AS day, COALESCE(SUM(p.amount), 0)::bigint AS amount
         FROM payments p
         INNER JOIN invoices i ON i.id = p.invoice_id
         WHERE p.reversed_at IS NULL
           AND i.currency = {selected_currency}
           AND p.date >= {trend_start}
           AND p.date < {tomorrow}
         GROUP BY p.date"
    )
    .select_as::<DayTotal>()
    .await?;

    let sales_map: HashMap<Date, i64> = sales_rows.into_iter().map(|r| (r.day, r.amount)).collect();
    let collected_map: HashMap<Date, i64> = collected_rows.into_iter().map(|r| (r.day, r.amount)).collect();
    let factor = 10_i64.pow(active_precision) as f64;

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

    let fmt_def =
        |minor: i64| money::format_with_precision(minor, &settings.currency, default_precision, &settings.format, true);
    let converted_totals = serde_json::json!({
        "currency": settings.currency,
        "today_sales_formatted": fmt_def(conv_today),
        "month_sales_formatted": fmt_def(conv_month),
        "collected_month_formatted": fmt_def(conv_collected),
        "outstanding_formatted": fmt_def(conv_outstanding),
    });

    Ok(inertia::render(
        "Dashboard",
        props! {
            kpis => active_kpis,
            converted_totals => converted_totals,
            currency_totals => currency_totals,
            currencies => ordered_codes,
            trend => trend,
            overdue => overdue_invoices,
            recent => recent_invoices,
            currency => selected_currency,
            default_currency => settings.currency,
            format => settings.format,
            precision => active_precision,
        },
    ))
}
