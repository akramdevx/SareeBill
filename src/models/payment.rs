use laravel::model::{BelongsTo, Changes, Hooks, model};
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil::Date};

use super::Invoice;

#[model(hooks)]
pub struct Payment {
    pub id: i64,
    pub token: Uuid,
    pub invoice_id: i64,
    pub amount: i64,
    pub currency: Option<String>,
    pub paid_amount: Option<i64>,
    #[default]
    pub exchange_rate: f64,
    pub date: Date,
    pub method: String,
    pub reference: Option<String>,
    pub notes: Option<String>,
    pub reversed_at: Option<Timestamp>,
    pub reverse_reason: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub invoice: BelongsTo<Invoice>,
}

impl Hooks for Payment {
    /// A payment only ever accepts its reversal.
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        let only_reversal = changes.old(Payment::reversed_at).is_none()
            && changes.new(Payment::reversed_at).is_some()
            && changes.new(Payment::reverse_reason).is_some()
            && changes
                .columns()
                .all(|column| column == "reversed_at" || column == "reverse_reason");

        laravel::abort_if(!only_reversal, 409)?;

        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        Err(laravel::abort(409))
    }
}
