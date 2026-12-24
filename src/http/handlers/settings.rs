use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::billing::money;
use crate::models::{Invoice, Product, Setting};

#[laravel::input]
#[validate(authenticated)]
pub struct SettingsInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(255))]
    pub tax_id: Option<String>,
    #[validate(max_length(40))]
    pub phone: Option<String>,
    #[validate(email, max_length(255))]
    pub email: Option<String>,
    #[validate(max_length(2000))]
    pub address: Option<String>,
    #[validate(image, max_kilobytes(2048))]
    pub logo: Option<UploadedFile>,
    #[validate(required)]
    pub currency: String,
    #[validate(required)]
    pub format: String,
    #[validate(required)]
    pub locale: String,
    #[validate(required, max_length(30))]
    pub prefix: String,
    #[validate(required, max_length(6))]
    pub tax_rate: String,
    #[validate(max_length(5000))]
    pub terms: Option<String>,
    #[validate(max_length(2000))]
    pub footer: Option<String>,
}

async fn currency_locked() -> laravel::Result<bool> {
    Ok(Product::query().exists().await? || Invoice::query().exists().await?)
}

pub async fn edit() -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let locked = currency_locked().await?;

    Ok(inertia::render(
        "settings/Edit",
        props! {
            settings => serde_json::json!({
                "name": settings.name,
                "logo": settings.logo,
                "phone": settings.phone,
                "email": settings.email,
                "tax_id": settings.tax_id,
                "address": settings.address,
                "terms": settings.terms,
                "footer": settings.footer,
                "currency": settings.currency,
                "format": settings.format,
                "locale": settings.locale,
                "prefix": settings.prefix,
                "tax_rate": money::decimal(settings.tax_rate as i64, 2),
                "next_number": settings.next_number,
            }),
            currencies => money::CURRENCIES,
            currency_locked => locked,
        },
    ))
}

pub async fn update(
    session: Session,
    Valid(form): Valid<SettingsInput>,
) -> laravel::Result<Redirect> {
    if !money::CURRENCIES.contains(&form.currency.as_str()) {
        invalid!(currency => lang::get!("Check this value, quantity or rate."));
    }
    if !matches!(form.format.as_str(), "before" | "after") {
        invalid!(format => lang::get!("Check this value, quantity or rate."));
    }
    if !matches!(form.locale.as_str(), "en" | "ar") {
        invalid!(locale => lang::get!("The selected locale is invalid."));
    }
    let tax_rate = money::parse(form.tax_rate.trim(), 2)
        .filter(|value| *value <= 10_000)
        .ok_or_else(|| {
            crate::billing::invalid(
                "tax_rate",
                lang::get!("Enter a percentage between 0 and 100."),
            )
        })? as i32;

    if let Some(logo) = &form.logo {
        let mime = logo.content_type();
        if !matches!(mime, Some("image/png" | "image/jpeg")) {
            invalid!(logo => lang::get!("Upload a PNG or JPEG image up to 2 MB."));
        }
    }

    let uploaded_path = match &form.logo {
        Some(logo) => {
            let ext = match logo.content_type() {
                Some("image/png") => "png",
                _ => "jpg",
            };
            let filename = format!("{}.{ext}", laravel::str::uuid());
            Some(logo.store_as("logos", &filename).disk("local").await?)
        }
        None => None,
    };

    let next_locale = form.locale.clone();
    db::transaction(async |_| {
        let mut settings = Setting::query()
            .filter(Setting::id.eq(1))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        if settings.currency != form.currency && currency_locked().await? {
            invalid!(currency => lang::get!("Currency cannot change after products or invoices exist."));
        }

        let logo = uploaded_path.clone().or_else(|| settings.logo.clone());
        update!(settings {
            name: form.name.trim(),
            tax_id: clean_opt(form.tax_id),
            phone: clean_opt(form.phone),
            email: clean_opt(form.email),
            address: clean_opt(form.address),
            logo,
            currency: form.currency.as_str(),
            format: form.format.as_str(),
            locale: form.locale.as_str(),
            prefix: form.prefix.trim(),
            tax_rate,
            terms: clean_opt(form.terms),
            footer: clean_opt(form.footer),
        })
        .await?;

        Ok(())
    })
    .await?;

    session.put("locale", &next_locale);

    Ok(Redirect::to("/settings").with("status", lang::get!("Saved.")))
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}
