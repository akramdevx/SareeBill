use laravel::lang;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::billing::actions::{self, InvoiceData, PaymentData};
use crate::billing::calculator::Item;
use crate::billing::document;
use crate::billing::money;
use crate::http::middleware::is_supported;
use crate::models::{Invoice, Payment, Seller, Setting};

#[laravel::input]
#[validate(authenticated)]
pub struct CancelInvoice {
    #[validate(required, max_length(500))]
    pub reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct PayInvoice {
    pub token: Uuid,
    #[validate(required, max_length(24))]
    pub amount: String,
    pub currency: Option<String>,
    pub exchange_rate: Option<f64>,
    pub date: Date,
    #[validate(required)]
    pub method: String,
    #[validate(max_length(255))]
    pub reference: Option<String>,
    #[validate(max_length(2000))]
    pub notes: Option<String>,
}

#[laravel::query]
pub struct DocumentQuery {
    pub paper: Option<String>,
    pub lang: Option<String>,
}

/// Issues an existing draft invoice, assigning the next sequential number and freezing it.
pub async fn issue(mut invoice: Invoice) -> laravel::Result<Redirect> {
    invoice.load(Invoice::items).await?;
    let precision = invoice.precision as u32;
    let data = InvoiceData {
        token: invoice.token,
        currency: invoice.currency.clone(),
        customer_id: invoice.customer_id,
        issue_date: invoice.issue_date,
        due_date: invoice.due_date,
        notes: invoice.notes.clone(),
        terms: invoice.terms.clone(),
        items: invoice
            .items
            .iter()
            .map(|item| Item {
                product_id: item.product_id,
                description: item.description.clone(),
                unit: item.unit.clone(),
                quantity: money::trim(item.quantity, 3),
                price: money::decimal(item.price, precision),
            })
            .collect(),
        discount_type: invoice.discount_type.clone(),
        discount_value: money::trim(
            invoice.discount_value,
            if invoice.discount_type == "percent" {
                2
            } else {
                precision
            },
        ),
        tax_rate: money::trim(invoice.tax_rate, 2),
        revision: Some(invoice.revision),
    };

    let issued = actions::save(&data, Some(&invoice), true).await?;

    Ok(Redirect::to(format!("/invoices/{}", issued.id)).with("status", lang::get!("Invoice issued.")))
}

pub async fn duplicate(invoice: Invoice) -> laravel::Result<Redirect> {
    let copy = actions::duplicate(invoice.id).await?;

    Ok(Redirect::to(format!("/invoices/{}/edit", copy.id)).with("status", lang::get!("Invoice duplicated.")))
}

pub async fn cancel(invoice: Invoice, Valid(form): Valid<CancelInvoice>) -> laravel::Result<Redirect> {
    actions::cancel(invoice.id, form.reason.trim()).await?;

    Ok(Redirect::to(format!("/invoices/{}", invoice.id)).with("status", lang::get!("Invoice cancelled.")))
}

pub async fn pay(invoice: Invoice, Valid(form): Valid<PayInvoice>) -> laravel::Result<Redirect> {
    if !matches!(form.method.as_str(), "cash" | "card" | "bank" | "other") {
        invalid!(method => lang::get!("Check this value, quantity or rate."));
    }

    actions::pay(
        invoice.id,
        &PaymentData {
            token: form.token,
            amount: form.amount.trim().to_owned(),
            date: form.date,
            method: form.method,
            reference: clean_opt(form.reference),
            notes: clean_opt(form.notes),
            paid_currency: clean_opt(form.currency),
            exchange_rate: form.exchange_rate,
        },
    )
    .await?;

    Ok(Redirect::to(format!("/invoices/{}", invoice.id)).with("status", lang::get!("Payment recorded.")))
}

pub async fn preview(mut invoice: Invoice, Query(query): Query<DocumentQuery>) -> laravel::Result<Response> {
    let (paper, locale) = validate_document_options(&query)?;
    invoice.load(Invoice::items).await?;
    invoice.load_sum(Invoice::receipts, Payment::amount).await?;

    if invoice.number.is_none() {
        invoice.seller = current_seller().await?;
    }

    let logo = document::load_logo_data_uri(invoice.seller.logo.as_deref()).await;
    let html = document::render_html(&invoice, &paper, &locale, logo.as_deref(), false);

    Ok(html
        .into_response()
        .with_header("content-type", "text/html; charset=utf-8")
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}

pub async fn pdf(mut invoice: Invoice, Query(query): Query<DocumentQuery>) -> laravel::Result<Response> {
    let (paper, locale) = validate_document_options(&query)?;
    invoice.load(Invoice::items).await?;
    invoice.load_sum(Invoice::receipts, Payment::amount).await?;

    if invoice.number.is_none() {
        invoice.seller = current_seller().await?;
    }

    let logo = document::load_logo_data_uri(invoice.seller.logo.as_deref()).await;
    let html = document::render_html(&invoice, &paper, &locale, logo.as_deref(), true);
    let bytes = document::render_pdf(&html).await?;

    let filename = format!("attachment; filename=\"invoice-{}-{paper}.pdf\"", invoice.id);

    Ok(bytes
        .into_response()
        .with_header("content-type", "application/pdf")
        .with_header("content-disposition", filename)
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff"))
}

async fn current_seller() -> laravel::Result<Seller> {
    let setting = Setting::current().await?;
    Ok(Seller {
        name: setting.name,
        address: setting.address,
        phone: setting.phone,
        email: setting.email,
        tax_id: setting.tax_id,
        logo: setting.logo,
        format: setting.format,
        footer: setting.footer,
    })
}

fn validate_document_options(query: &DocumentQuery) -> laravel::Result<(String, String)> {
    let paper = query.paper.as_deref().unwrap_or("a4");
    if !document::is_valid_paper(paper) {
        invalid!(paper => lang::get!("Invalid paper size."));
    }

    let current = lang::locale();
    let locale = query.lang.as_deref().unwrap_or(&current);
    if !is_supported(locale) {
        invalid!(lang => lang::get!("The selected locale is invalid."));
    }

    Ok((paper.to_owned(), locale.to_owned()))
}

fn clean_opt(value: Option<String>) -> Option<String> {
    value.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty())
}
