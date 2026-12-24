use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: Option<String>,
    #[column("type")]
    pub kind: String,
    pub description: Option<String>,
    pub unit: String,
    pub price: i64,
    pub currency: Option<String>,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
