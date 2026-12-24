use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::{civil::Date, today};
use laravel::validation::invalid;

use crate::models::{Currency, ExchangeRate, Setting};

#[laravel::input]
#[validate(authenticated)]
pub struct ExchangeRateInput {
    #[validate(required, max_length(10))]
    pub from_currency: String,
    #[validate(required, max_length(10))]
    pub to_currency: String,
    pub rate: f64,
    pub effective_date: Option<Date>,
    #[validate(max_length(500))]
    pub notes: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let currencies = Currency::query()
        .latest(Currency::is_default)
        .order_by(Currency::code)
        .get()
        .await?;

    let history = ExchangeRate::query()
        .latest(ExchangeRate::effective_date)
        .latest(ExchangeRate::id)
        .limit(50)
        .get()
        .await?;

    Ok(inertia::render(
        "exchange_rates/Index",
        props! {
            default_currency => settings.currency,
            today => today().to_string(),
            currencies => currencies.into_iter().map(|c| serde_json::json!({
                "id": c.id,
                "code": c.code,
                "name": c.name,
                "symbol": c.symbol,
                "precision": c.precision,
                "exchange_rate": c.exchange_rate,
                "active": c.active,
                "is_default": c.is_default,
            })).collect::<Vec<_>>(),
            history => history.into_iter().map(|r| serde_json::json!({
                "id": r.id,
                "from_currency": r.from_currency,
                "to_currency": r.to_currency,
                "rate": r.rate,
                "effective_date": r.effective_date.to_string(),
                "notes": r.notes,
            })).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(Valid(form): Valid<ExchangeRateInput>) -> laravel::Result<Redirect> {
    let from = form.from_currency.trim().to_uppercase();
    let to = form.to_currency.trim().to_uppercase();

    if from == to {
        invalid!(to_currency => lang::get!("Choose two different currencies."));
    }
    if !form.rate.is_finite() || form.rate <= 0.0 {
        invalid!(rate => lang::get!("Enter a positive exchange rate."));
    }

    let from_cur = Currency::find_by_code(&from)
        .await?
        .ok_or_else(|| crate::billing::invalid("from_currency", lang::get!("The selected currency is invalid.")))?;
    let to_cur = Currency::find_by_code(&to)
        .await?
        .ok_or_else(|| crate::billing::invalid("to_currency", lang::get!("The selected currency is invalid.")))?;

    let effective_date = form.effective_date.unwrap_or_else(today);
    let notes = form
        .notes
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty());
    let rate = form.rate;

    db::transaction(async |_| {
        create!(ExchangeRate {
            from_currency: from.as_str(),
            to_currency: to.as_str(),
            rate,
            effective_date,
            notes: notes.clone(),
        })
        .await?;

        // Sync the live `currencies.exchange_rate` (units of default currency per 1 unit).
        let settings = Setting::current().await?;
        if to == settings.currency {
            let from_id = from_cur.id;
            db::query!("UPDATE currencies SET exchange_rate = {rate}, updated_at = NOW() WHERE id = {from_id}")
                .update()
                .await?;
        } else if from == settings.currency {
            let inverse = 1.0 / rate;
            let to_id = to_cur.id;
            db::query!("UPDATE currencies SET exchange_rate = {inverse}, updated_at = NOW() WHERE id = {to_id}")
                .update()
                .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/exchange-rates").with("status", lang::get!("Exchange rate updated.")))
}

pub async fn destroy(exchange_rate: ExchangeRate) -> laravel::Result<Redirect> {
    exchange_rate.delete().await?;
    Ok(Redirect::to("/exchange-rates").with("status", lang::get!("Deleted.")))
}
