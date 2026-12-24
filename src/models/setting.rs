use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;

#[model]
pub struct Setting {
    pub id: i64,
    #[default]
    pub name: String,
    pub logo: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<String>,
    pub terms: Option<String>,
    pub footer: Option<String>,
    #[default]
    pub currency: String,
    #[default]
    pub format: String,
    #[default]
    pub locale: String,
    #[default]
    pub prefix: String,
    #[default]
    pub tax_rate: i32,
    #[default]
    pub next_number: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Setting {
    /// The single settings row, which every invoice reads its business details from.
    pub async fn current() -> laravel::Result<Self> {
        Setting::find(1).await?.or_abort(404)
    }
}
