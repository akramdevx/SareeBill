use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::billing::money;
use crate::models::{Currency, Product, Setting};

#[laravel::query]
pub struct ProductFilters {
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub currency: Option<String>,
    pub active: Option<bool>,
    pub sort: Option<String>,
    pub dir: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProductInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(max_length(64))]
    pub sku: Option<String>,
    #[serde(rename = "type")]
    #[validate(required)]
    pub kind: String,
    #[validate(max_length(2000))]
    pub description: Option<String>,
    #[validate(required, max_length(32))]
    pub unit: String,
    #[validate(required, max_length(20))]
    pub price: String,
    #[validate(max_length(10))]
    pub currency: Option<String>,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let all_currencies = Currency::query().order_by(Currency::code).get().await?;
    let precision_map: std::collections::HashMap<String, u32> = all_currencies
        .iter()
        .map(|c| (c.code.clone(), c.precision as u32))
        .collect();
    let default_precision = precision_map
        .get(&settings.currency)
        .copied()
        .unwrap_or_else(|| money::precision(&settings.currency));
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let kind = filters
        .kind
        .as_deref()
        .filter(|value| matches!(*value, "product" | "service"));
    let currency_filter = filters
        .currency
        .as_deref()
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty());
    let sort = match filters.sort.as_deref() {
        Some("name" | "sku" | "type" | "unit" | "price" | "active") => {
            filters.sort.as_deref().unwrap()
        }
        _ => "name",
    };
    let dir = match filters.dir.as_deref() {
        Some("desc") => "desc",
        _ => "asc",
    };
    let asc = dir == "asc";

    let matching_ids: Option<Vec<i64>> = if let Some(term) = search {
        let pattern = format!("%{term}%");
        let rows = laravel::db::query!(
            "SELECT id FROM products
             WHERE name ILIKE {pattern}
                OR sku ILIKE {pattern}
                OR description ILIKE {pattern}
                OR unit ILIKE {pattern}
                OR type ILIKE {pattern}
                OR currency ILIKE {pattern}"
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

    let mut query = Product::query()
        .when_some(kind, |query, value| query.filter(Product::kind.eq(value)))
        .when_some(currency_filter.as_deref(), |query, code| {
            query.filter(Product::currency.eq(code))
        })
        .when_some(filters.active, |query, active| query.filter(Product::active.eq(active)));

    if let Some(ids) = matching_ids {
        if ids.is_empty() {
            query = query.filter(Product::id.eq(-1i64));
        } else {
            query = query.filter(Product::id.is_in(ids));
        }
    }

    let query = match (sort, asc) {
        ("sku", true) => query.order_by(Product::sku),
        ("sku", false) => query.latest(Product::sku),
        ("type", true) => query.order_by(Product::kind),
        ("type", false) => query.latest(Product::kind),
        ("unit", true) => query.order_by(Product::unit),
        ("unit", false) => query.latest(Product::unit),
        ("price", true) => query.order_by(Product::price),
        ("price", false) => query.latest(Product::price),
        ("active", true) => query.order_by(Product::active),
        ("active", false) => query.latest(Product::active),
        (_, true) => query.order_by(Product::name),
        (_, false) => query.latest(Product::name),
    };

    let products = query
        .paginate(25)
        .await?
        .with_query_string()
        .map(|product| {
            let eff_currency = product
                .currency
                .as_deref()
                .unwrap_or(&settings.currency);
            let eff_precision = precision_map
                .get(eff_currency)
                .copied()
                .unwrap_or_else(|| money::precision(eff_currency));
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "sku": product.sku,
                "type": product.kind,
                "unit": product.unit,
                "price": product.price,
                "currency": product.currency,
                "effective_currency": eff_currency,
                "price_decimal": money::decimal(product.price, eff_precision),
                "price_formatted": money::format_with_precision(product.price, eff_currency, eff_precision, &settings.format, true),
                "active": product.active,
            })
        });

    Ok(inertia::render(
        "products/Index",
        props! {
            products => products,
            filters => serde_json::json!({
                "search": search.unwrap_or_default(),
                "type": kind.unwrap_or_default(),
                "currency": currency_filter.unwrap_or_default(),
                "active": filters.active,
                "sort": sort,
                "dir": dir,
            }),
            currencies => serialize_currencies(&all_currencies),
            currency => settings.currency,
            precision => default_precision,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let currencies = Currency::active_list().await?;
    let precision = currencies
        .iter()
        .find(|c| c.code == settings.currency)
        .map(|c| c.precision as u32)
        .unwrap_or_else(|| money::precision(&settings.currency));
    Ok(inertia::render(
        "products/Create",
        props! {
            currency => settings.currency,
            precision => precision,
            currencies => serialize_currencies(&currencies),
        },
    ))
}

pub async fn store(Valid(form): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let (currency, price) = parse_product_fields(&form, &settings.currency, None).await?;

    let product = create!(Product {
        name: form.name.trim(),
        sku: clean_opt(form.sku),
        kind: form.kind.as_str(),
        description: clean_opt(form.description),
        unit: form.unit.trim(),
        price,
        currency,
        active: form.active,
    })
    .await?;

    Ok(Redirect::to(format!("/products/{}/edit", product.id)).with("status", lang::get!("Saved.")))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let currencies = Currency::active_list().await?;
    let eff_currency = product
        .currency
        .as_deref()
        .unwrap_or(&settings.currency);
    let precision = match Currency::find_by_code(eff_currency).await? {
        Some(c) => c.precision as u32,
        None => money::precision(eff_currency),
    };

    Ok(inertia::render(
        "products/Edit",
        props! {
            product => serde_json::json!({
                "id": product.id,
                "name": product.name,
                "sku": product.sku,
                "type": product.kind,
                "description": product.description,
                "unit": product.unit,
                "currency": product.currency.unwrap_or_default(),
                "price": money::decimal(product.price, precision),
                "price_minor": product.price,
                "active": product.active,
            }),
            currency => settings.currency,
            precision => precision,
            currencies => serialize_currencies(&currencies),
        },
    ))
}

pub async fn update(mut product: Product, Valid(form): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let existing = product.currency.clone();
    let (currency, price) = parse_product_fields(&form, &settings.currency, existing.as_deref()).await?;

    update!(product {
        name: form.name.trim(),
        sku: clean_opt(form.sku),
        kind: form.kind.as_str(),
        description: clean_opt(form.description),
        unit: form.unit.trim(),
        price,
        currency,
        active: form.active,
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

async fn parse_product_fields(
    form: &ProductInput,
    default_currency: &str,
    existing_currency: Option<&str>,
) -> laravel::Result<(Option<String>, i64)> {
    if !matches!(form.kind.as_str(), "product" | "service") {
        invalid!(type => lang::get!("Check this value, quantity or rate."));
    }

    let chosen = clean_opt(form.currency.clone()).map(|code| code.to_uppercase());
    let precision = if let Some(ref code) = chosen {
        let row = Currency::find_by_code(code)
            .await?
            .ok_or_else(|| crate::billing::invalid("currency", lang::get!("The selected currency is invalid.")))?;
        let keeping_existing = existing_currency.is_some_and(|c| c == row.code);
        if !row.active && !keeping_existing {
            invalid!(currency => lang::get!("This currency is inactive."));
        }
        row.precision as u32
    } else {
        match Currency::find_by_code(default_currency).await? {
            Some(c) => c.precision as u32,
            None => money::precision(default_currency),
        }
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

    Ok((chosen, price))
}

fn serialize_currencies(currencies: &[Currency]) -> Vec<serde_json::Value> {
    currencies
        .iter()
        .map(|c| {
            serde_json::json!({
                "code": c.code,
                "name": c.name,
                "symbol": c.symbol,
                "precision": c.precision,
                "active": c.active,
                "is_default": c.is_default,
            })
        })
        .collect()
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
