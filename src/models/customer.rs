use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::Invoice;

#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub notes: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub invoices: HasMany<Invoice>,
}
