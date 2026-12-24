use std::collections::{BTreeMap, HashMap};

use laravel::db::{self, col};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::money;
use crate::models::{Currency, Invoice, Payment, Setting};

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

impl Report {
    /// Computes totals across ALL matching records (not just the current page), grouped by currency.
    pub async fn totals(&self) -> laravel::Result<ReportTotals> {
        let settings = Setting::current().await?;
        let currencies = Currency::query().get().await?;
        let rate_map: HashMap<String, f64> = currencies
            .iter()
            .map(|c| (c.code.clone(), c.exchange_rate))
            .collect();
        let prec_map: HashMap<String, u32> = currencies
            .iter()
            .map(|c| (c.code.clone(), c.precision as u32))
            .collect();
        let default_prec = prec_map
            .get(&settings.currency)
            .copied()
            .unwrap_or_else(|| money::precision(&settings.currency));

        // BTreeMap<currency, (precision, count, total_minor, balance_minor)>
        let mut buckets: BTreeMap<String, (u32, usize, i64, i64)> = BTreeMap::new();

        match self.kind {
            Kind::Balances => {
                for row in self.balances().get::<Balance>().await? {
                    let entry = buckets
                        .entry(row.currency.clone())
                        .or_insert((row.precision as u32, 0, 0, 0));
                    entry.1 += 1;
                    entry.3 += row.outstanding;
                }
            }
            Kind::Payments => {
                for payment in self.payments().get().await? {
                    if payment.reversed_at.is_some() {
                        continue;
                    }
                    let code = payment.invoice.currency.clone();
                    let prec = payment.invoice.precision as u32;
                    let entry = buckets.entry(code).or_insert((prec, 0, 0, 0));
                    entry.1 += 1;
                    entry.2 += payment.amount;
                }
            }
            _ => {
                for invoice in self.invoices().get().await? {
                    let paid = invoice.collected();
                    let entry = buckets
                        .entry(invoice.currency.clone())
                        .or_insert((invoice.precision as u32, 0, 0, 0));
                    entry.1 += 1;
                    entry.2 += invoice.total;
                    entry.3 += invoice.balance(paid);
                }
            }
        }

        let mut conv_count = 0usize;
        let mut conv_total = 0i64;
        let mut conv_balance = 0i64;

        let by_currency: Vec<CurrencyTotal> = buckets
            .into_iter()
            .map(|(code, (prec, count, total, balance))| {
                let rate = rate_map.get(&code).copied().unwrap_or(1.0);
                conv_count += count;
                conv_total += money::convert_minor(total, prec, default_prec, rate).unwrap_or(0);
                conv_balance += money::convert_minor(balance, prec, default_prec, rate).unwrap_or(0);

                CurrencyTotal {
                    total_formatted: money::format_with_precision(
                        total,
                        &code,
                        prec,
                        &settings.format,
                        true,
                    ),
                    balance_formatted: money::format_with_precision(
                        balance,
                        &code,
                        prec,
                        &settings.format,
                        true,
                    ),
                    currency: code,
                    count,
                }
            })
            .collect();

        let converted = if by_currency.len() > 1 {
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

        Ok(ReportTotals {
            by_currency,
            converted,
        })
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
            ],
        };

        keys.iter().map(|key| laravel::lang::get!(*key)).collect()
    }

    /// One page of rows, each already formatted for reading.
    pub async fn page(&self) -> laravel::Result<Paginator<Vec<String>>> {
        let today = laravel::time::today();
        let settings = Setting::current().await?;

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
        .map(|record| self.cells(&record, &settings, today, true)))
    }

    /// Every row, ungrouped and safe to open in a spreadsheet.
    pub async fn rows(&self) -> laravel::Result<Vec<Vec<String>>> {
        let today = laravel::time::today();
        let settings = Setting::current().await?;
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
            .map(|record| self.cells(record, &settings, today, false))
            .collect())
    }

    fn cells(&self, record: &Record, settings: &Setting, today: Date, grouped: bool) -> Vec<String> {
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
                ]
            }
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
                query.filter(Payment::invoice_id.is_in(
                    db::table("invoices")
                        .select(["id"])
                        .filter(col("currency").eq(code)),
                ))
            })
            .when_some(self.from, |query, from| query.filter(Payment::date.ge(from)))
            .when_some(self.to, |query, to| query.filter(Payment::date.le(to)))
            .latest(Payment::date)
            .latest(Payment::id)
    }

    fn balances(&self) -> db::Builder {
        let collected = db::table("payments")
            .select(("invoice_id", col("amount").sum().alias("collected")))
            .filter(col("reversed_at").is_null())
            .group_by(["invoice_id"]);

        db::table("invoices")
            .left_join(
                db::sub(collected, "receipts"),
                col("receipts.invoice_id").eq(col("invoices.id")),
            )
            .left_join("customers", col("customers.id").eq(col("invoices.customer_id")))
            .select((
                "invoices.customer_id",
                col("customers.name").alias("customer_name"),
                col("invoices.currency").alias("currency"),
                col("invoices.precision").alias("precision"),
                db::raw!("sum(invoices.total - coalesce(receipts.collected, 0))").alias("outstanding"),
            ))
            .filter(Invoice::issued())
            .when_some(self.currency.as_deref(), |query, code| {
                query.filter(Invoice::currency.eq(code))
            })
            .when_some(self.from, |query, from| query.filter(Invoice::issue_date.ge(from)))
            .when_some(self.to, |query, to| query.filter(Invoice::issue_date.le(to)))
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
