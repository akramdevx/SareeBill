use laravel::lang;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::billing::money;
use crate::models::{Currency, Customer, Product, Setting};

#[laravel::input]
#[validate(authenticated)]
pub struct QuickCustomerInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct QuickProductInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(64))]
    pub sku: Option<String>,
    #[serde(rename = "type", default = "default_kind")]
    pub kind: String,
    #[serde(default = "default_unit")]
    #[validate(required, max_length(32))]
    pub unit: String,
    #[validate(max_length(10))]
    pub currency: Option<String>,
    #[validate(required, max_length(20))]
    pub price: String,
}

fn default_kind() -> String {
    "product".to_owned()
}

fn default_unit() -> String {
    "pc".to_owned()
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

pub async fn customer(Valid(form): Valid<QuickCustomerInput>) -> laravel::Result<Response> {
    let customer = create!(Customer {
        name: form.name.trim(),
        phone: clean_opt(form.phone),
        email: clean_opt(form.email),
    })
    .await?;

    Ok(laravel::http::Json(serde_json::json!({
        "id": customer.id,
        "name": customer.name,
        "phone": customer.phone,
        "email": customer.email,
    }))
    .into_response())
}

pub async fn product(Valid(form): Valid<QuickProductInput>) -> laravel::Result<Response> {
    if !matches!(form.kind.as_str(), "product" | "service") {
        invalid!(type => lang::get!("Check this value, quantity or rate."));
    }

    let settings = Setting::current().await?;
    let chosen = clean_opt(form.currency).map(|c| c.to_uppercase());
    let eff_currency = chosen
        .clone()
        .unwrap_or_else(|| settings.currency.clone());
    let precision = match Currency::find_by_code(&eff_currency).await? {
        Some(c) => c.precision as u32,
        None => money::precision(&eff_currency),
    };

    let price = money::parse(form.price.trim(), precision).ok_or_else(|| {
        crate::billing::invalid(
            "price",
            lang::get!(
                "Enter a non-negative number with up to :digits decimal places.",
                digits = precision
            ),
        )
    })?;

    let product = create!(Product {
        name: form.name.trim(),
        sku: clean_opt(form.sku),
        kind: form.kind.as_str(),
        unit: form.unit.trim(),
        currency: chosen,
        price,
        active: true,
    })
    .await?;

    Ok(laravel::http::Json(serde_json::json!({
        "id": product.id,
        "name": product.name,
        "unit": product.unit,
        "type": product.kind,
        "price": product.price,
        "currency": eff_currency,
        "price_decimal": money::decimal(product.price, precision),
        "price_formatted": money::format_with_precision(product.price, &eff_currency, precision, &settings.format, true),
    }))
    .into_response())
}
