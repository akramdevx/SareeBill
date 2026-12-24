use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{civil::Date, today};

use super::{calculator, invalid, money};
use crate::models::{Currency, Customer, Invoice, InvoiceItem, Party, Payment, Product, Seller, Setting};

/// Everything the invoice form submits, after its fields have been validated.
pub struct InvoiceData {
    pub token: Uuid,
    /// The currency chosen for this invoice (validated against the `currencies` table).
    pub currency: String,
    pub customer_id: Option<i64>,
    pub issue_date: Date,
    pub due_date: Option<Date>,
    pub notes: Option<String>,
    pub terms: Option<String>,
    pub items: Vec<calculator::Item>,
    pub discount_type: String,
    pub discount_value: String,
    pub tax_rate: String,
    /// The draft's revision the form was built from, to detect a draft edited in two places.
    pub revision: Option<i32>,
}

/// Everything the payment form submits, after its fields have been validated.
pub struct PaymentData {
    pub token: Uuid,
    pub amount: String,
    pub date: Date,
    pub method: String,
    pub reference: Option<String>,
    pub notes: Option<String>,
    /// Optional currency the customer paid in (defaults to the invoice's currency).
    pub paid_currency: Option<String>,
    /// Exchange rate: 1 unit of `paid_currency` equals `exchange_rate` units of `invoice.currency`.
    pub exchange_rate: Option<f64>,
}

/// A billing action was no longer allowed, or the record changed underneath the form.
fn conflict() -> laravel::Error {
    invalid(
        "invoice",
        laravel::lang::get!("The record changed or this action is no longer allowed. Refresh and try again."),
    )
}

fn check(allowed: bool) -> laravel::Result<()> {
    if allowed { Ok(()) } else { Err(conflict()) }
}

async fn lock_settings() -> laravel::Result<Setting> {
    Setting::query()
        .filter(Setting::id.eq(1))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn lock_invoice(id: i64) -> laravel::Result<Invoice> {
    Invoice::query()
        .filter(Invoice::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

/// The amount collected on an invoice by the payments that weren't reversed.
pub async fn collected(invoice_id: i64) -> laravel::Result<i64> {
    Ok(Payment::query()
        .filter(Payment::invoice_id.eq(invoice_id) & Payment::reversed_at.is_null())
        .sum(Payment::amount)
        .await?
        .unwrap_or(0))
}

/// Saves an invoice. Without `draft` it creates one; a request replayed with the same token
/// returns the invoice it created the first time. With `issue`, the invoice gets the next number
/// and becomes immutable.
pub async fn save(data: &InvoiceData, draft: Option<&Invoice>, issue: bool) -> laravel::Result<Invoice> {
    db::transaction_with_attempts(5, async |_| {
        // Every write serializes on the settings row, so numbers stay sequential.
        let mut settings = lock_settings().await?;

        if draft.is_none() {
            let previous = Invoice::first_where(Invoice::token.eq(data.token)).await?;

            if let Some(previous) = previous {
                return Ok(previous);
            }
        }

        let mut draft = match draft {
            Some(draft) => Some(lock_invoice(draft.id).await?),
            None => None,
        };
        if let Some(invoice) = &draft {
            let revision = data.revision.unwrap_or(invoice.revision);

            check(invoice.number.is_none() && invoice.revision == revision)?;
        }
        let requested_code = data.currency.trim().to_uppercase();
        let currency = Currency::find_by_code(&requested_code)
            .await?
            .ok_or_else(|| invalid("currency", laravel::lang::get!("The selected currency is invalid.")))?;
        let keeping_existing = draft.as_ref().is_some_and(|inv| inv.currency == currency.code);
        if !currency.active && !keeping_existing {
            return Err(invalid(
                "currency",
                laravel::lang::get!("This currency is inactive and cannot be used for new invoices."),
            ));
        }

        let precision = currency.precision as u32;
        let totals = calculator::calculate(
            &calculator::Amounts {
                items: &data.items,
                discount_type: &data.discount_type,
                discount_value: &data.discount_value,
                tax_rate: &data.tax_rate,
            },
            precision,
        )?;

        let product_ids: Vec<i64> = totals.lines.iter().filter_map(|line| line.product_id).collect();
        let active: Vec<i64> = Product::query()
            .filter(Product::active.eq(true))
            .filter(Product::id.is_in(&product_ids))
            .pluck(Product::id)
            .await?;

        for (index, line) in totals.lines.iter().enumerate() {
            if line.product_id.is_some_and(|id| !active.contains(&id)) {
                return Err(invalid(
                    format!("items.{index}.product_id"),
                    laravel::lang::get!("This item is no longer active."),
                ));
            }
        }

        let customer = match data.customer_id {
            Some(id) => Some(Customer::find_or_fail(id).await?),
            None => None,
        };
        let seller = Seller {
            name: settings.name.clone(),
            address: settings.address.clone(),
            phone: settings.phone.clone(),
            email: settings.email.clone(),
            tax_id: settings.tax_id.clone(),
            logo: settings.logo.clone(),
            format: settings.format.clone(),
            footer: settings.footer.clone(),
        };
        let buyer = customer.as_ref().map(|customer| Party {
            name: customer.name.clone(),
            address: customer.address.clone(),
            phone: customer.phone.clone(),
            email: customer.email.clone(),
            tax_id: customer.tax_id.clone(),
        });

        let number = if issue {
            let number = format!("{}{:06}", settings.prefix, settings.next_number);

            settings.increment(Setting::next_number, 1).await?;
            Some(number)
        } else {
            None
        };

        let mut invoice = if let Some(invoice) = draft.as_mut() {
            update!(invoice {
                issue_date: data.issue_date,
                due_date: data.due_date,
                customer_id: customer.as_ref().map(|customer| customer.id),
                seller,
                buyer,
                currency: currency.code.clone(),
                precision: precision as i16,
                exchange_rate: currency.exchange_rate,
                discount_type: totals.discount_type.clone(),
                subtotal: totals.subtotal,
                discount_value: totals.discount_value,
                discount: totals.discount,
                tax_rate: totals.tax_rate,
                tax: totals.tax,
                total: totals.total,
                notes: data.notes.clone(),
                terms: data.terms.clone(),
                revision += 1,
                number,
            })
            .await?;

            InvoiceItem::query()
                .filter(InvoiceItem::invoice_id.eq(invoice.id))
                .delete()
                .await?;

            invoice.clone()
        } else {
            create!(Invoice {
                token: data.token,
                number,
                issue_date: data.issue_date,
                due_date: data.due_date,
                customer_id: customer.as_ref().map(|customer| customer.id),
                seller,
                buyer,
                currency: currency.code.clone(),
                precision: precision as i16,
                exchange_rate: currency.exchange_rate,
                discount_type: totals.discount_type.clone(),
                subtotal: totals.subtotal,
                discount_value: totals.discount_value,
                discount: totals.discount,
                tax_rate: totals.tax_rate,
                tax: totals.tax,
                total: totals.total,
                notes: data.notes.clone(),
                terms: data.terms.clone(),
            })
            .await?
        };

        for line in &totals.lines {
            create!(invoice.items() {
                product_id: line.product_id,
                description: &line.description,
                unit: &line.unit,
                quantity: line.quantity,
                price: line.price,
                amount: line.amount,
            })
            .await?;
        }

        invoice.load(Invoice::items).await?;

        Ok(invoice)
    })
    .await
}

/// Copies an invoice, issued or not, into a new draft dated today and without a due date.
pub async fn duplicate(invoice_id: i64) -> laravel::Result<Invoice> {
    db::transaction_with_attempts(5, async |_| {
        let mut original = lock_invoice(invoice_id).await?;
        original.load(Invoice::items).await?;

        let mut copy = create!(Invoice {
            token: laravel::str::uuid(),
            issue_date: today(),
            customer_id: original.customer_id,
            seller: original.seller.clone(),
            buyer: original.buyer.clone(),
            currency: original.currency.clone(),
            precision: original.precision,
            discount_type: original.discount_type.clone(),
            subtotal: original.subtotal,
            discount_value: original.discount_value,
            discount: original.discount,
            tax_rate: original.tax_rate,
            tax: original.tax,
            total: original.total,
            notes: original.notes.clone(),
            terms: original.terms.clone(),
        })
        .await?;

        for item in &original.items {
            create!(copy.items() {
                product_id: item.product_id,
                description: &item.description,
                unit: &item.unit,
                quantity: item.quantity,
                price: item.price,
                amount: item.amount,
            })
            .await?;
        }

        copy.load(Invoice::items).await?;

        Ok(copy)
    })
    .await
}

/// Cancels an issued invoice that nothing was ever collected on, keeping it on record.
pub async fn cancel(invoice_id: i64, reason: &str) -> laravel::Result<Invoice> {
    db::transaction_with_attempts(5, async |_| {
        let mut invoice = lock_invoice(invoice_id).await?;

        check(invoice.number.is_some() && invoice.cancelled_at.is_none())?;
        check(collected(invoice.id).await? == 0)?;

        update!(invoice {
            cancelled_at: laravel::now(),
            cancel_reason: reason,
        })
        .await?;

        Ok(invoice)
    })
    .await
}

/// Records a payment on an issued invoice. A request replayed with the same token returns the
/// payment it created the first time.
pub async fn pay(invoice_id: i64, data: &PaymentData) -> laravel::Result<Payment> {
    db::transaction_with_attempts(5, async |_| {
        let invoice = lock_invoice(invoice_id).await?;

        if let Some(previous) = Payment::first_where(Payment::token.eq(data.token)).await? {
            check(previous.invoice_id == invoice.id)?;

            return Ok(previous);
        }

        check(invoice.number.is_some() && invoice.cancelled_at.is_none())?;

        if data.date < invoice.issue_date {
            return Err(invalid(
                "date",
                laravel::lang::get!("Payment date must be on or after issuance."),
            ));
        }

        let inv_precision = invoice.precision as u32;
        let requested_currency = data
            .paid_currency
            .as_deref()
            .map(|c| c.trim().to_uppercase())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| invoice.currency.clone());

        let (paid_currency, paid_amount, exchange_rate, settled_amount) =
            if requested_currency == invoice.currency {
                let amt = money::parse(&data.amount, inv_precision).ok_or_else(|| {
                    invalid(
                        "amount",
                        laravel::lang::get!(
                            "Enter a non-negative number with up to :digits decimal places.",
                            digits = inv_precision
                        ),
                    )
                })?;
                (invoice.currency.clone(), amt, 1.0, amt)
            } else {
                let pay_cur = Currency::find_by_code(&requested_currency)
                    .await?
                    .ok_or_else(|| invalid("currency", laravel::lang::get!("The selected currency is invalid.")))?;
                let inv_cur = Currency::find_by_code(&invoice.currency).await?;
                let pay_prec = pay_cur.precision as u32;
                let paid_amt = money::parse(&data.amount, pay_prec).ok_or_else(|| {
                    invalid(
                        "amount",
                        laravel::lang::get!(
                            "Enter a non-negative number with up to :digits decimal places.",
                            digits = pay_prec
                        ),
                    )
                })?;

                // Default rate: (pay_cur value in default) / (inv_cur value in default).
                let inv_to_default = inv_cur.map(|c| c.exchange_rate).unwrap_or(invoice.exchange_rate);
                let rate = data
                    .exchange_rate
                    .filter(|r| r.is_finite() && *r > 0.0)
                    .unwrap_or_else(|| {
                        if inv_to_default > 0.0 {
                            pay_cur.exchange_rate / inv_to_default
                        } else {
                            1.0
                        }
                    });
                let settled = money::convert_minor(paid_amt, pay_prec, inv_precision, rate)
                    .ok_or_else(|| invalid("amount", laravel::lang::get!("Could not convert this amount.")))?;
                (pay_cur.code, paid_amt, rate, settled)
            };

        let balance = invoice.balance(collected(invoice.id).await?);

        if settled_amount == 0 || settled_amount > balance {
            return Err(invalid(
                "amount",
                laravel::lang::get!("Enter a positive payment no larger than the outstanding amount."),
            ));
        }

        let payment = create!(invoice.payments() {
            token: data.token,
            amount: settled_amount,
            currency: paid_currency,
            paid_amount,
            exchange_rate,
            date: data.date,
            method: data.method.clone(),
            reference: data.reference.clone(),
            notes: data.notes.clone(),
        })
        .await?;

        Ok(payment)
    })
    .await
}

/// Reverses a payment, which stops counting against its invoice but stays on record.
pub async fn reverse(payment_id: i64, reason: &str) -> laravel::Result<Payment> {
    db::transaction_with_attempts(5, async |_| {
        let held = Payment::first_where(Payment::id.eq(payment_id)).await?.or_abort(404)?;

        // Payments of one invoice queue behind each other, so balances never drift.
        lock_invoice(held.invoice_id).await?;

        let mut payment = Payment::query()
            .filter(Payment::id.eq(payment_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        check(payment.reversed_at.is_none())?;

        update!(payment {
            reversed_at: laravel::now(),
            reverse_reason: reason,
        })
        .await?;

        Ok(payment)
    })
    .await
}
