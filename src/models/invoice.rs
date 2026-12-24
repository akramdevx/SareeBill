use laravel::db::{self, col};
use laravel::model::{BelongsTo, Changes, HasMany, Hooks, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date, today};
use serde::{Deserialize, Serialize};

use super::{Customer, Payment};

/// The party details frozen on an invoice when it was saved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct Party {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub tax_id: Option<String>,
}

/// The seller snapshot, which also carries the printing options of the business at the time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
pub struct Seller {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub tax_id: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub footer: Option<String>,
}

fn default_format() -> String {
    "after".to_owned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Unpaid,
    Partial,
    Paid,
    Overdue,
    Cancelled,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Unpaid => "unpaid",
            Self::Partial => "partial",
            Self::Paid => "paid",
            Self::Overdue => "overdue",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn all() -> [Status; 6] {
        [
            Self::Draft,
            Self::Unpaid,
            Self::Partial,
            Self::Paid,
            Self::Overdue,
            Self::Cancelled,
        ]
    }
}

#[model(hooks)]
pub struct Invoice {
    pub id: i64,
    pub token: Uuid,
    pub number: Option<String>,
    pub customer_id: Option<i64>,
    pub seller: Seller,
    pub buyer: Option<Party>,
    pub currency: String,
    pub precision: i16,
    #[default]
    pub exchange_rate: f64,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    pub discount_type: String,
    pub subtotal: i64,
    pub discount_value: i64,
    pub discount: i64,
    pub tax_rate: i64,
    pub tax: i64,
    pub total: i64,
    pub notes: Option<String>,
    pub terms: Option<String>,
    pub cancelled_at: Option<Timestamp>,
    pub cancel_reason: Option<String>,
    #[default]
    pub revision: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub customer: BelongsTo<Option<Customer>>,
    #[has_many]
    pub items: HasMany<InvoiceItem>,
    #[has_many]
    pub payments: HasMany<Payment>,
    #[has_many(filter = Payment::reversed_at.is_null())]
    pub receipts: HasMany<Payment>,
}

impl Invoice {
    /// Invoices that were issued and not cancelled, which are the ones that count.
    pub fn issued() -> db::Condition {
        Invoice::number.is_not_null() & Invoice::cancelled_at.is_null()
    }

    fn collected_sum() -> db::Builder {
        db::table("payments")
            .select([db::raw!("coalesce(sum(amount), 0)")])
            .filter(col("payments.invoice_id").eq(col("invoices.id")) & col("reversed_at").is_null())
    }

    /// Issued invoices that are paid in full.
    pub fn paid_status() -> db::Condition {
        Self::issued() & Invoice::total.eq(Self::collected_sum())
    }

    /// Issued invoices that still have a balance, whether or not it is overdue.
    pub fn open_status() -> db::Condition {
        Self::issued() & Invoice::total.gt(Self::collected_sum())
    }

    /// Issued invoices with a balance past its due date.
    pub fn overdue() -> db::Condition {
        Self::open_status() & Invoice::due_date.lt(today())
    }

    /// Issued invoices with a balance due today or later that nothing was paid on yet.
    pub fn unpaid_status() -> db::Condition {
        Self::open_status()
            & (Invoice::due_date.is_null() | Invoice::due_date.ge(today()))
            & !Invoice::receipts.exists()
    }

    /// Issued invoices with a balance that were paid at least something on.
    pub fn partial_status() -> db::Condition {
        Self::open_status() & (Invoice::due_date.is_null() | Invoice::due_date.ge(today())) & Invoice::receipts.exists()
    }

    /// The payments that still count, from the `receipts` sum the query loaded.
    pub fn collected(&self) -> i64 {
        self.receipts.sum(Payment::amount)
    }

    pub fn balance(&self, paid: i64) -> i64 {
        if self.number.is_none() || self.cancelled_at.is_some() {
            0
        } else {
            self.total - paid
        }
    }

    pub fn status(&self, paid: i64, today: Date) -> Status {
        if self.cancelled_at.is_some() {
            return Status::Cancelled;
        }
        if self.number.is_none() {
            return Status::Draft;
        }
        let balance = self.balance(paid);
        if balance == 0 {
            return Status::Paid;
        }
        if self.due_date.is_some_and(|due| due < today) {
            return Status::Overdue;
        }
        if balance < self.total {
            Status::Partial
        } else {
            Status::Unpaid
        }
    }

    pub fn money(&self, minor: i64) -> String {
        crate::billing::money::format_with_precision(
            minor,
            &self.currency,
            self.precision as u32,
            &self.seller.format,
            true,
        )
    }
}

impl Hooks for Invoice {
    /// Drafts stay editable; an issued invoice only ever accepts its cancellation.
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        let was_issued = changes.old(Invoice::number).is_some();
        let was_cancelled = changes.old(Invoice::cancelled_at).is_some();

        let only_cancellation = !was_cancelled
            && changes.new(Invoice::cancelled_at).is_some()
            && changes.new(Invoice::cancel_reason).is_some()
            && changes
                .columns()
                .all(|column| column == "cancelled_at" || column == "cancel_reason");

        laravel::abort_if(was_issued && !only_cancellation, 409)?;

        Ok(())
    }

    /// Invoices are never deleted; cancel them instead.
    async fn deleting(&self) -> laravel::Result<()> {
        Err(laravel::abort(409))
    }
}

#[model(hooks)]
pub struct InvoiceItem {
    pub id: i64,
    pub invoice_id: i64,
    pub product_id: Option<i64>,
    pub description: String,
    pub unit: Option<String>,
    pub quantity: i64,
    pub price: i64,
    pub amount: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Hooks for InvoiceItem {
    /// Lines are immutable once written; a draft is re-saved by replacing its lines.
    async fn updating(&mut self, _: &Changes<Self>) -> laravel::Result<()> {
        Err(laravel::abort(409))
    }

    async fn deleting(&self) -> laravel::Result<()> {
        Err(laravel::abort(409))
    }
}
