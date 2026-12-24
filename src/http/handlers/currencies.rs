use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Currency, Invoice, Product, Setting};

#[laravel::query]
pub struct CurrencyFilters {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CurrencyInput {
    #[validate(required, max_length(10))]
    pub code: String,
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, max_length(16))]
    pub symbol: String,
    pub precision: i16,
    #[serde(default = "default_rate")]
    pub exchange_rate: f64,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub is_default: bool,
}

fn default_rate() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

fn normalize_code(raw: &str) -> laravel::Result<String> {
    let code = raw.trim().to_uppercase();
    if code.len() < 2
        || code.len() > 10
        || !code.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        invalid!(code => lang::get!("Enter a 2–10 character currency code (letters or digits)."));
    }
    Ok(code)
}

async fn currency_usage(code: &str) -> laravel::Result<(i64, i64)> {
    let invoice_count = Invoice::query()
        .filter(Invoice::currency.eq(code))
        .count()
        .await? as i64;
    let product_count = Product::query()
        .filter(Product::currency.eq(code))
        .count()
        .await? as i64;
    Ok((invoice_count, product_count))
}

async fn set_default_in_tx(currency_id: i64, code: &str) -> laravel::Result<()> {
    db::query!("UPDATE currencies SET is_default = false, updated_at = NOW() WHERE id <> {currency_id} AND is_default = true")
        .update()
        .await?;
    db::query!("UPDATE currencies SET is_default = true, active = true, updated_at = NOW() WHERE id = {currency_id}")
        .update()
        .await?;
    db::query!("UPDATE settings SET currency = {code}, updated_at = NOW() WHERE id = 1")
        .update()
        .await?;
    Ok(())
}

pub async fn index(Query(filters): Query<CurrencyFilters>) -> laravel::Result<Page> {
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let sort = match filters.sort.as_deref() {
        Some("code" | "name" | "symbol" | "precision" | "active" | "is_default") => {
            filters.sort.as_deref().unwrap()
        }
        _ => "is_default",
    };
    let dir = match filters.dir.as_deref() {
        Some("asc") => "asc",
        Some("desc") => "desc",
        _ => {
            if sort == "is_default" {
                "desc"
            } else {
                "asc"
            }
        }
    };
    let asc = dir == "asc";

    let matching_ids: Option<Vec<i64>> = if let Some(term) = search {
        let pattern = format!("%{term}%");
        let rows = db::query!(
            "SELECT id FROM currencies
             WHERE code ILIKE {pattern}
                OR name ILIKE {pattern}
                OR symbol ILIKE {pattern}"
        )
        .select()
        .await?;
        let mut ids = Vec::with_capacity(rows.len());
        for row in rows {
            ids.push(row.try_get::<i64>("id")?);
        }
        Some(ids)
    } else {
        None
    };

    let mut query = Currency::query()
        .when_some(filters.active, |query, active| {
            query.filter(Currency::active.eq(active))
        });

    if let Some(ids) = matching_ids {
        if ids.is_empty() {
            query = query.filter(Currency::id.eq(-1i64));
        } else {
            query = query.filter(Currency::id.is_in(ids));
        }
    }

    let query = match (sort, asc) {
        ("code", true) => query.order_by(Currency::code),
        ("code", false) => query.latest(Currency::code),
        ("name", true) => query.order_by(Currency::name),
        ("name", false) => query.latest(Currency::name),
        ("symbol", true) => query.order_by(Currency::symbol),
        ("symbol", false) => query.latest(Currency::symbol),
        ("precision", true) => query.order_by(Currency::precision),
        ("precision", false) => query.latest(Currency::precision),
        ("active", true) => query.order_by(Currency::active).order_by(Currency::code),
        ("active", false) => query.latest(Currency::active).order_by(Currency::code),
        (_, true) => query.order_by(Currency::is_default).order_by(Currency::code),
        (_, false) => query.latest(Currency::is_default).order_by(Currency::code),
    };

    let all_rows = query.get().await?;
    let mut rows = Vec::with_capacity(all_rows.len());
    for currency in all_rows {
        let (invoice_count, product_count) = currency_usage(&currency.code).await?;
        rows.push(serde_json::json!({
            "id": currency.id,
            "code": currency.code,
            "name": currency.name,
            "symbol": currency.symbol,
            "precision": currency.precision,
            "exchange_rate": currency.exchange_rate,
            "active": currency.active,
            "is_default": currency.is_default,
            "invoice_count": invoice_count,
            "product_count": product_count,
        }));
    }

    Ok(inertia::render(
        "currencies/Index",
        props! {
            currencies => rows,
            filters => serde_json::json!({
                "search": search.unwrap_or_default(),
                "active": filters.active,
                "sort": sort,
                "dir": dir,
            }),
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render("currencies/Create", props! {}))
}

pub async fn store(Valid(form): Valid<CurrencyInput>) -> laravel::Result<Redirect> {
    let code = normalize_code(&form.code)?;
    if !(0..=4).contains(&form.precision) {
        invalid!(precision => lang::get!("Precision must be between 0 and 4."));
    }
    if Currency::find_by_code(&code).await?.is_some() {
        invalid!(code => lang::get!("This currency code already exists."));
    }

    let make_default = form.is_default;
    let active = if make_default { true } else { form.active };
    let exchange_rate = if make_default {
        1.0
    } else if form.exchange_rate.is_finite() && form.exchange_rate > 0.0 {
        form.exchange_rate
    } else {
        invalid!(exchange_rate => lang::get!("Enter a positive exchange rate."));
    };

    let currency = db::transaction(async |_| {
        let currency = create!(Currency {
            code: code.as_str(),
            name: form.name.trim(),
            symbol: form.symbol.trim(),
            precision: form.precision,
            exchange_rate,
            active,
            is_default: make_default,
        })
        .await?;

        if make_default {
            set_default_in_tx(currency.id, &currency.code).await?;
        }

        Ok(currency)
    })
    .await?;

    Ok(Redirect::to(format!("/currencies/{}/edit", currency.id)).with("status", lang::get!("Saved.")))
}

pub async fn edit(currency: Currency) -> laravel::Result<Page> {
    let (invoice_count, product_count) = currency_usage(&currency.code).await?;

    Ok(inertia::render(
        "currencies/Edit",
        props! {
            currency => serde_json::json!({
                "id": currency.id,
                "code": currency.code,
                "name": currency.name,
                "symbol": currency.symbol,
                "precision": currency.precision,
                "exchange_rate": currency.exchange_rate,
                "active": currency.active,
                "is_default": currency.is_default,
                "invoice_count": invoice_count,
                "product_count": product_count,
            }),
        },
    ))
}

pub async fn update(mut currency: Currency, Valid(form): Valid<CurrencyInput>) -> laravel::Result<Redirect> {
    let code = normalize_code(&form.code)?;
    if !(0..=4).contains(&form.precision) {
        invalid!(precision => lang::get!("Precision must be between 0 and 4."));
    }

    let (invoice_count, product_count) = currency_usage(&currency.code).await?;
    let code_locked = invoice_count > 0 || product_count > 0;
    if code != currency.code && code_locked {
        invalid!(code => lang::get!("Currency code cannot change after it is used in products or invoices."));
    }

    if code != currency.code && Currency::find_by_code(&code).await?.is_some() {
        invalid!(code => lang::get!("This currency code already exists."));
    }

    let make_default = form.is_default || currency.is_default;
    let active = if make_default { true } else { form.active };
    if currency.is_default && !form.active {
        invalid!(active => lang::get!("The default currency must remain active."));
    }
    let exchange_rate = if make_default {
        1.0
    } else if form.exchange_rate.is_finite() && form.exchange_rate > 0.0 {
        form.exchange_rate
    } else {
        invalid!(exchange_rate => lang::get!("Enter a positive exchange rate."));
    };

    db::transaction(async |_| {
        update!(currency {
            code: code.as_str(),
            name: form.name.trim(),
            symbol: form.symbol.trim(),
            precision: form.precision,
            exchange_rate,
            active,
            is_default: make_default,
        })
        .await?;

        if make_default {
            set_default_in_tx(currency.id, &code).await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

pub async fn make_default(currency: Currency) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        set_default_in_tx(currency.id, &currency.code).await
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Default currency updated.")))
}

pub async fn destroy(currency: Currency) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    if currency.is_default || currency.code == settings.currency {
        invalid!(currency => lang::get!("The default currency cannot be deleted."));
    }

    let (invoice_count, product_count) = currency_usage(&currency.code).await?;
    if invoice_count > 0 || product_count > 0 {
        invalid!(currency => lang::get!("This currency is in use and cannot be deleted. Deactivate it instead."));
    }

    currency.delete().await?;

    Ok(Redirect::to("/currencies").with("status", lang::get!("Deleted.")))
}
