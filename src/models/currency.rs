use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Currency {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub symbol: String,
    #[default]
    pub precision: i16,
    #[default]
    pub exchange_rate: f64,
    #[default]
    pub active: bool,
    #[default]
    pub is_default: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Currency {
    pub async fn active_list() -> laravel::Result<Vec<Self>> {
        Currency::query()
            .filter(Currency::active.eq(true))
            .latest(Currency::is_default)
            .order_by(Currency::code)
            .get()
            .await
    }

    pub async fn default_currency() -> laravel::Result<Option<Self>> {
        Currency::first_where(Currency::is_default.eq(true)).await
    }

    pub async fn find_by_code(code: &str) -> laravel::Result<Option<Self>> {
        Currency::first_where(Currency::code.eq(code.trim().to_uppercase())).await
    }
}
