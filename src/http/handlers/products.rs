use laravel::inertia::{self, Page, props};
use laravel::lang;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::billing::money;
use crate::models::{Product, Setting};

#[laravel::query]
pub struct ProductFilters {
    pub search: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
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
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let precision = money::precision(&settings.currency);
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let kind = filters
        .kind
        .as_deref()
        .filter(|value| matches!(*value, "product" | "service"));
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
                OR type ILIKE {pattern}"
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
            serde_json::json!({
                "id": product.id,
                "name": product.name,
                "sku": product.sku,
                "type": product.kind,
                "unit": product.unit,
                "price": product.price,
                "price_decimal": money::decimal(product.price, precision),
                "price_formatted": money::format(product.price, &settings.currency, &settings.format, true),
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
                "active": filters.active,
                "sort": sort,
                "dir": dir,
            }),
            currency => settings.currency,
            precision => precision,
        },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let precision = money::precision(&settings.currency);
    Ok(inertia::render(
        "products/Create",
        props! {
            currency => settings.currency,
            precision => precision,
        },
    ))
}

pub async fn store(Valid(form): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let price = parse_product_fields(&form, &settings.currency)?;

    let product = create!(Product {
        name: form.name.trim(),
        sku: clean_opt(form.sku),
        kind: form.kind.as_str(),
        description: clean_opt(form.description),
        unit: form.unit.trim(),
        price,
        active: form.active,
    })
    .await?;

    Ok(Redirect::to(format!("/products/{}/edit", product.id)).with("status", lang::get!("Saved.")))
}

pub async fn edit(product: Product) -> laravel::Result<Page> {
    let settings = Setting::current().await?;
    let precision = money::precision(&settings.currency);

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
                "price": money::decimal(product.price, precision),
                "price_minor": product.price,
                "active": product.active,
            }),
            currency => settings.currency,
            precision => precision,
        },
    ))
}

pub async fn update(mut product: Product, Valid(form): Valid<ProductInput>) -> laravel::Result<Redirect> {
    let settings = Setting::current().await?;
    let price = parse_product_fields(&form, &settings.currency)?;

    update!(product {
        name: form.name.trim(),
        sku: clean_opt(form.sku),
        kind: form.kind.as_str(),
        description: clean_opt(form.description),
        unit: form.unit.trim(),
        price,
        active: form.active,
    })
    .await?;

    Ok(Redirect::back().with("status", lang::get!("Saved.")))
}

fn parse_product_fields(form: &ProductInput, currency: &str) -> laravel::Result<i64> {
    if !matches!(form.kind.as_str(), "product" | "service") {
        invalid!(type => lang::get!("Check this value, quantity or rate."));
    }

    let precision = money::precision(currency);
    money::parse(form.price.trim(), precision).ok_or_else(|| {
        crate::billing::invalid(
            "price",
            lang::get!(
                "Enter a non-negative number with up to :digits decimal places.",
                digits = precision
            ),
        )
    })
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
