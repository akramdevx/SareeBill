use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, col};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::money;
use crate::models::{Currency, ExchangeRate, Invoice, Payment, Setting};

struct RateBook {
    default_currency: String,
    default_precision: u32,
    live_rates: HashMap<String, f64>,
    history: Vec<ExchangeRate>,
}

impl RateBook {
    async fn load(default_currency: &str) -> laravel::Result<Self> {
        let currencies = Currency::query().get().await?;
        let live_rates: HashMap<String, f64> = currencies.iter().map(|c| (c.code.clone(), c.exchange_rate)).collect();
        let default_precision = currencies
            .iter()
            .find(|c| c.code == default_currency)
            .map(|c| c.precision as u32)
            .unwrap_or_else(|| money::precision(default_currency));
        let history = ExchangeRate::query()
            .order_by(ExchangeRate::effective_date)
            .order_by(ExchangeRate::id)
            .get()
            .await?;

        Ok(Self {
            default_currency: default_currency.to_owned(),
            default_precision,
            live_rates,
            history,
        })
    }

    /// Resolves the exchange rate for `1 unit of from` in `default_currency` as of `date`.
    fn rate_on(&self, from: &str, date: Date, invoice_snapshot: f64) -> f64 {
        if from == self.default_currency {
            return 1.0;
        }
        // Prefer the latest historical rate effective on or before `date`.
        for row in self.history.iter().rev() {
            if row.effective_date <= date {
                if row.from_currency == from && row.to_currency == self.default_currency && row.rate > 0.0 {
                    return row.rate;
                }
                if row.from_currency == self.default_currency && row.to_currency == from && row.rate > 0.0 {
                    return 1.0 / row.rate;
                }
            }
        }
        if invoice_snapshot.is_finite() && invoice_snapshot > 0.0 && invoice_snapshot != 1.0 {
            return invoice_snapshot;
        }
        self.live_rates.get(from).copied().unwrap_or(1.0)
    }
}

fn format_rate(rate: f64) -> String {
    let text = format!("{rate:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// How many rows a report page shows.
pub const PER_PAGE: u64 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Sales,
    Paid,
    Open,
    Balances,
    Payments,
}

impl Kind {
    pub fn all() -> [Kind; 5] {
        [Kind::Sales, Kind::Paid, Kind::Open, Kind::Balances, Kind::Payments]
    }

    fn key(self) -> &'static str {
        match self {
            Kind::Sales => "Sales",
            Kind::Paid => "Paid invoices",
            Kind::Open => "Unpaid invoices",
            Kind::Balances => "Customer balances",
            Kind::Payments => "Payment history",
        }
    }
}

/// One customer's open balance for a single currency, for the balances report.
#[derive(db::FromRow)]
pub struct Balance {
    pub customer_id: Option<i64>,
    pub customer_name: Option<String>,
    pub currency: String,
    pub precision: i16,
    pub outstanding: i64,
}

enum Record {
    Invoice(Box<Invoice>),
    Payment(Box<Payment>),
    Balance(Balance),
}

/// A report over the ledger, limited to records dated from `from` up to and including `to`.
pub struct Report {
    pub kind: Kind,
    pub from: Option<Date>,
    pub to: Option<Date>,
    pub currency: Option<String>,
}

/// Totals for a report grouped by currency (plus an optional converted total in the default currency).
#[derive(Clone, Debug, Serialize)]
pub struct ReportTotals {
    pub by_currency: Vec<CurrencyTotal>,
    pub converted: Option<CurrencyTotal>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CurrencyTotal {
    pub currency: String,
    pub count: usize,
    pub total_formatted: String,
    pub balance_formatted: String,
}

#[derive(db::FromRow)]
struct TotalGroup {
    currency: String,
    precision: i16,
    rate_date: Date,
    snapshot_rate: f64,
    total: i64,
    balance: i64,
    count: i64,
}

impl Report {
    /// Computes totals across ALL matching records (not just the current page), grouped by currency.
    pub async fn totals(&self) -> laravel::Result<ReportTotals> {
        let settings = Setting::current().await?;
        let rates = RateBook::load(&settings.currency).await?;
        let default_prec = rates.default_precision;

        // BTreeMap<currency, (precision, count, total_minor, balance_minor)>
        let mut buckets: BTreeMap<String, (u32, usize, i64, i64)> = BTreeMap::new();
        let mut conv_count = 0usize;
        let mut conv_total = 0i64;
        let mut conv_balance = 0i64;

        let groups = db::table(db::sub(self.total_amounts(), "amounts"))
            .select((
                "currency",
                "precision",
                "rate_date",
                "snapshot_rate",
                "total",
                "balance",
                db::raw!("count(*)").alias("count"),
            ))
            .group_by([
                "currency",
                "precision",
                "rate_date",
                "snapshot_rate",
                "total",
                "balance",
            ])
            .get::<TotalGroup>()
            .await?;

        // Group identical amounts so conversion still rounds each individual record before summing.
        for group in groups {
            let prec = group.precision as u32;
            let rate = rates.rate_on(&group.currency, group.rate_date, group.snapshot_rate);
            let entry = buckets.entry(group.currency).or_insert((prec, 0, 0, 0));
            entry.1 += group.count as usize;
            entry.2 += group.total * group.count;
            entry.3 += group.balance * group.count;
            conv_count += group.count as usize;
            conv_total += money::convert_minor(group.total, prec, default_prec, rate).unwrap_or(0) * group.count;
            conv_balance += money::convert_minor(group.balance, prec, default_prec, rate).unwrap_or(0) * group.count;
        }

        let by_currency: Vec<CurrencyTotal> = buckets
            .into_iter()
            .map(|(code, (prec, count, total, balance))| CurrencyTotal {
                total_formatted: money::format_with_precision(total, &code, prec, &settings.format, true),
                balance_formatted: money::format_with_precision(balance, &code, prec, &settings.format, true),
                currency: code,
                count,
            })
            .collect();

        let converted =
            if !by_currency.is_empty() && (by_currency.len() > 1 || by_currency[0].currency != settings.currency) {
                Some(CurrencyTotal {
                    currency: settings.currency.clone(),
                    count: conv_count,
                    total_formatted: money::format_with_precision(
                        conv_total,
                        &settings.currency,
                        default_prec,
                        &settings.format,
                        true,
                    ),
                    balance_formatted: money::format_with_precision(
                        conv_balance,
                        &settings.currency,
                        default_prec,
                        &settings.format,
                        true,
                    ),
                })
            } else {
                None
            };

        Ok(ReportTotals { by_currency, converted })
    }

    pub fn title(&self) -> String {
        laravel::lang::get!(self.kind.key())
    }

    pub fn headings(&self) -> Vec<String> {
        let keys: &[&str] = match self.kind {
            Kind::Balances => &["Customer", "Currency", "Outstanding balance"],
            Kind::Payments => &[
                "Invoice number",
                "Payment date",
                "Payment method",
                "Reference",
                "Amount",
                "Status",
            ],
            _ => &[
                "Invoice number",
                "Customer",
                "Issue date",
                "Status",
                "Total",
                "Balance due",
                "Exchange rate",
                "Converted total",
            ],
        };

        keys.iter().map(|key| laravel::lang::get!(*key)).collect()
    }

    /// One page of rows, each already formatted for reading.
    pub async fn page(&self) -> laravel::Result<Paginator<Vec<String>>> {
        let today = laravel::time::today();
        let settings = Setting::current().await?;
        let rates = RateBook::load(&settings.currency).await?;

        Ok(match self.kind {
            Kind::Balances => self
                .balances()
                .paginate::<Balance>(PER_PAGE)
                .await?
                .map(Record::Balance),
            Kind::Payments => self
                .payments()
                .paginate(PER_PAGE)
                .await?
                .map(|p| Record::Payment(Box::new(p))),
            _ => self
                .invoices()
                .paginate(PER_PAGE)
                .await?
                .map(|i| Record::Invoice(Box::new(i))),
        }
        .with_query_string()
        .map(|record| self.cells(&record, &settings, &rates, today, true)))
    }

    /// Every row, ungrouped and safe to open in a spreadsheet.
    pub async fn rows(&self) -> laravel::Result<Vec<Vec<String>>> {
        let today = laravel::time::today();
        let settings = Setting::current().await?;
        let rates = RateBook::load(&settings.currency).await?;
        let records: Vec<Record> = match self.kind {
            Kind::Balances => self
                .balances()
                .get::<Balance>()
                .await?
                .into_iter()
                .map(Record::Balance)
                .collect(),
            Kind::Payments => self
                .payments()
                .get()
                .await?
                .into_iter()
                .map(|p| Record::Payment(Box::new(p)))
                .collect(),
            _ => self
                .invoices()
                .get()
                .await?
                .into_iter()
                .map(|i| Record::Invoice(Box::new(i)))
                .collect(),
        };

        Ok(records
            .iter()
            .map(|record| self.cells(record, &settings, &rates, today, false))
            .collect())
    }

    fn cells(&self, record: &Record, settings: &Setting, rates: &RateBook, today: Date, grouped: bool) -> Vec<String> {
        let text = |key: &str| laravel::lang::get!(key);

        match record {
            Record::Balance(balance) => vec![
                balance
                    .customer_name
                    .clone()
                    .unwrap_or_else(|| text("Walk-in customer")),
                balance.currency.clone(),
                money::format_with_precision(
                    balance.outstanding,
                    &balance.currency,
                    balance.precision as u32,
                    &settings.format,
                    grouped,
                ),
            ],
            Record::Payment(payment) => vec![
                payment.invoice.number.clone().unwrap_or_default(),
                payment.date.to_string(),
                text(method_label(&payment.method)),
                payment.reference.clone().unwrap_or_default(),
                money::format_with_precision(
                    payment.amount,
                    &payment.invoice.currency,
                    payment.invoice.precision as u32,
                    &payment.invoice.seller.format,
                    grouped,
                ),
                text(if payment.reversed_at.is_some() {
                    "Reversed"
                } else {
                    "Paid"
                }),
            ],
            Record::Invoice(invoice) => {
                let paid = invoice.collected();
                let fmt = |minor: i64| {
                    money::format_with_precision(
                        minor,
                        &invoice.currency,
                        invoice.precision as u32,
                        &invoice.seller.format,
                        grouped,
                    )
                };

                let rate = rates.rate_on(&invoice.currency, invoice.issue_date, invoice.exchange_rate);
                let inv_prec = invoice.precision as u32;
                let converted_total = money::convert_minor(invoice.total, inv_prec, rates.default_precision, rate)
                    .unwrap_or(invoice.total);
                let converted_formatted = money::format_with_precision(
                    converted_total,
                    &rates.default_currency,
                    rates.default_precision,
                    &settings.format,
                    grouped,
                );
                let rate_label = if invoice.currency == rates.default_currency {
                    "1".to_owned()
                } else {
                    format_rate(rate)
                };

                vec![
                    invoice.number.clone().unwrap_or_default(),
                    invoice
                        .buyer
                        .as_ref()
                        .map(|buyer| buyer.name.clone())
                        .unwrap_or_else(|| text("Walk-in customer")),
                    invoice.issue_date.to_string(),
                    text(status_label(invoice.status(paid, today).key())),
                    fmt(invoice.total),
                    fmt(invoice.balance(paid)),
                    rate_label,
                    converted_formatted,
                ]
            }
        }
    }

    fn total_amounts(&self) -> db::Builder {
        match self.kind {
            Kind::Balances => {
                let today = laravel::time::today();
                db::table(db::sub(self.balances().unordered(), "balances")).select((
                    "currency",
                    "precision",
                    db::raw!("{today}::date").alias("rate_date"),
                    db::raw!("0::double precision").alias("snapshot_rate"),
                    db::raw!("0::bigint").alias("total"),
                    db::raw!("outstanding::bigint").alias("balance"),
                ))
            }
            Kind::Payments => db::table("payments")
                .join("invoices", col("invoices.id").eq(col("payments.invoice_id")))
                .filter(col("payments.reversed_at").is_null())
                .when_some(self.currency.as_deref(), |q, code| q.filter(Invoice::currency.eq(code)))
                .when_some(self.from, |query, from| query.filter(Payment::date.ge(from)))
                .when_some(self.to, |query, to| query.filter(Payment::date.le(to)))
                .select((
                    "invoices.currency",
                    "invoices.precision",
                    col("payments.date").alias("rate_date"),
                    col("invoices.exchange_rate").alias("snapshot_rate"),
                    col("payments.amount").alias("total"),
                    db::raw!("0::bigint").alias("balance"),
                )),
            _ => self
                .issued_with_receipts()
                .when(self.kind == Kind::Paid, |query| {
                    query.filter(db::raw!("invoices.total = coalesce(receipts.collected, 0)"))
                })
                .when(self.kind == Kind::Open, |query| {
                    query.filter(db::raw!("invoices.total > coalesce(receipts.collected, 0)"))
                })
                .select((
                    "invoices.currency",
                    "invoices.precision",
                    col("invoices.issue_date").alias("rate_date"),
                    col("invoices.exchange_rate").alias("snapshot_rate"),
                    "invoices.total",
                    db::raw!("(invoices.total - coalesce(receipts.collected, 0))::bigint").alias("balance"),
                )),
        }
    }

    fn invoices(&self) -> db::Builder<Invoice> {
        let status = match self.kind {
            Kind::Paid => Invoice::paid_status(),
            Kind::Open => Invoice::open_status(),
            _ => Invoice::issued(),
        };

        Invoice::query()
            .with_sum(Invoice::receipts, Payment::amount)
            .filter(status)
            .when_some(self.currency.as_deref(), |query, code| {
                query.filter(Invoice::currency.eq(code))
            })
            .when_some(self.from, |query, from| query.filter(Invoice::issue_date.ge(from)))
            .when_some(self.to, |query, to| query.filter(Invoice::issue_date.le(to)))
            .latest(Invoice::issue_date)
            .latest(Invoice::id)
    }

    fn payments(&self) -> db::Builder<Payment> {
        let currency_filter = self.currency.clone();
        Payment::query()
            .with(Payment::invoice)
            .when_some(currency_filter, |query, code| {
                query.filter(
                    Payment::invoice_id.is_in(db::table("invoices").select(["id"]).filter(col("currency").eq(code))),
                )
            })
            .when_some(self.from, |query, from| query.filter(Payment::date.ge(from)))
            .when_some(self.to, |query, to| query.filter(Payment::date.le(to)))
            .latest(Payment::date)
            .latest(Payment::id)
    }

    fn issued_with_receipts(&self) -> db::Builder {
        let collected = db::table("payments")
            .select(("invoice_id", col("amount").sum().alias("collected")))
            .filter(col("reversed_at").is_null())
            .group_by(["invoice_id"]);

        db::table("invoices")
            .left_join(
                db::sub(collected, "receipts"),
                col("receipts.invoice_id").eq(col("invoices.id")),
            )
            .filter(Invoice::issued())
            .when_some(self.currency.as_deref(), |q, code| q.filter(Invoice::currency.eq(code)))
            .when_some(self.from, |query, from| query.filter(Invoice::issue_date.ge(from)))
            .when_some(self.to, |query, to| query.filter(Invoice::issue_date.le(to)))
    }

    fn balances(&self) -> db::Builder {
        self.issued_with_receipts()
            .left_join("customers", col("customers.id").eq(col("invoices.customer_id")))
            .select((
                "invoices.customer_id",
                col("customers.name").alias("customer_name"),
                col("invoices.currency").alias("currency"),
                col("invoices.precision").alias("precision"),
                db::raw!("sum(invoices.total - coalesce(receipts.collected, 0))").alias("outstanding"),
            ))
            .group_by([
                "invoices.customer_id",
                "customers.name",
                "invoices.currency",
                "invoices.precision",
            ])
            .having(db::raw!("sum(invoices.total - coalesce(receipts.collected, 0)) > 0"))
            .order_by("invoices.customer_id")
            .order_by("invoices.currency")
    }
}

fn method_label(method: &str) -> &'static str {
    match method {
        "cash" => "Cash",
        "card" => "Card",
        "bank" => "Bank transfer",
        _ => "Other",
    }
}

fn status_label(status: &str) -> &'static str {
    match status {
        "draft" => "Draft",
        "unpaid" => "Unpaid",
        "partial" => "Partially paid",
        "paid" => "Paid",
        "overdue" => "Overdue",
        "cancelled" => "Cancelled",
        _ => "Draft",
    }
}

/// The rows of a report as CSV text, starting with a byte-order mark so Excel reads it as UTF-8.
pub fn csv(headings: &[String], rows: &[Vec<String>]) -> String {
    let body = std::iter::once(headings)
        .chain(rows.iter().map(Vec::as_slice))
        .map(|row| {
            row.iter()
                .map(|field| cell(&formula_safe(field)))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!("\u{feff}{body}\n")
}

/// Spreadsheet formulas run when the file opens, so a cell that starts with `=`, `+`, `@` or `-`
/// is quoted as text instead.
fn formula_safe(field: &str) -> std::borrow::Cow<'_, str> {
    let starts_formula = field
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
        .starts_with(['=', '+', '@', '-']);

    if starts_formula {
        std::borrow::Cow::Owned(format!("'{field}"))
    } else {
        std::borrow::Cow::Borrowed(field)
    }
}

fn cell(field: &str) -> String {
    let plain = !field.contains([',', '"', '\n', '\r', '\t']) && !field.starts_with(' ') && !field.ends_with(' ');

    if plain {
        field.to_owned()
    } else {
        format!("\"{}\"", field.replace('"', "\"\""))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_fields_and_prefixes_formulas() {
        let rows = vec![
            vec!["Acme, Inc".to_owned(), "plain".to_owned()],
            vec!["=SUM(A1)".to_owned(), "  @cmd".to_owned()],
            vec!["-5 USD".to_owned(), "say \"hi\"".to_owned()],
            vec!["\t+x".to_owned(), " leading".to_owned()],
        ];

        assert_eq!(
            csv(&["Customer".to_owned(), "Balance".to_owned()], &rows),
            "\u{feff}Customer,Balance\n\"Acme, Inc\",plain\n'=SUM(A1),'  @cmd\n'-5 USD,\"say \"\"hi\"\"\"\n\"'\t+x\",\" leading\"\n",
        );
    }
}
