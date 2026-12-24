use laravel::lang;

use super::{invalid, money};

/// One line of an invoice as the form submits it; the amounts are still decimal text.
pub struct Item {
    pub product_id: Option<i64>,
    pub description: String,
    pub unit: Option<String>,
    pub quantity: String,
    pub price: String,
}

/// The discount and tax an invoice form submits.
pub struct Amounts<'a> {
    pub items: &'a [Item],
    pub discount_type: &'a str,
    pub discount_value: &'a str,
    pub tax_rate: &'a str,
}

/// A line with its amounts resolved into minor units.
pub struct Line {
    pub product_id: Option<i64>,
    pub description: String,
    pub unit: Option<String>,
    pub quantity: i64,
    pub price: i64,
    pub amount: i64,
}

pub struct Totals {
    pub subtotal: i64,
    pub discount_type: String,
    pub discount_value: i64,
    pub discount: i64,
    pub tax_rate: i64,
    pub tax: i64,
    pub total: i64,
    pub lines: Vec<Line>,
}

const MAX_ITEMS: usize = 100;
/// One hundred percent, in hundredths.
const WHOLE: i64 = 10_000;

/// Computes an invoice's lines and totals. A result that isn't usable, such as a negative or too
/// precise amount, is reported on the form field that caused it.
pub fn calculate(amounts: &Amounts<'_>, precision: u32) -> laravel::Result<Totals> {
    if amounts.items.is_empty() || amounts.items.len() > MAX_ITEMS {
        return Err(invalid("items", lang::get!("Check this value, quantity or rate.")));
    }

    let mut lines = Vec::with_capacity(amounts.items.len());
    let mut subtotal: i128 = 0;

    for (index, item) in amounts.items.iter().enumerate() {
        let quantity = read(&item.quantity, 3).ok_or_else(|| reject(index, "quantity", 3))?;
        if quantity == 0 {
            return Err(reject(index, "quantity", 3));
        }

        let price = read(&item.price, precision).ok_or_else(|| reject(index, "price", precision))?;
        let amount = money::rounded(price, quantity, 1000)
            .ok_or_else(|| invalid(format!("items.{index}.price"), lang::get!("Amount too large.")))?;

        subtotal += i128::from(amount);
        lines.push(Line {
            product_id: item.product_id,
            description: item.description.clone(),
            unit: item.unit.clone(),
            quantity,
            price,
            amount,
        });
    }

    let percent = match amounts.discount_type {
        "percent" => true,
        "fixed" => false,
        _ => {
            return Err(invalid(
                "discount_type",
                lang::get!("Check this value, quantity or rate."),
            ));
        }
    };
    let discount_value = read(amounts.discount_value, if percent { 2 } else { precision })
        .filter(|value| !percent || *value <= WHOLE)
        .ok_or_else(|| reject_named("discount_value", if percent { 2 } else { precision }))?;

    let subtotal = i64::try_from(subtotal).map_err(|_| invalid("items", lang::get!("Amount too large.")))?;

    let discount = if percent {
        money::rounded(subtotal, discount_value, WHOLE)
            .ok_or_else(|| invalid("discount_value", lang::get!("Amount too large.")))?
    } else {
        discount_value
    };
    if discount > subtotal {
        return Err(invalid(
            "discount_value",
            lang::get!("Check this value, quantity or rate."),
        ));
    }

    let tax_rate = read(amounts.tax_rate, 2)
        .filter(|rate| *rate <= WHOLE)
        .ok_or_else(|| reject_named("tax_rate", 2))?;
    let tax = money::rounded(subtotal - discount, tax_rate, WHOLE)
        .ok_or_else(|| invalid("tax_rate", lang::get!("Amount too large.")))?;

    let total = subtotal
        .checked_sub(discount)
        .and_then(|taxable| taxable.checked_add(tax))
        .filter(|total| *total < 10_i64.pow(12 + precision))
        .ok_or_else(|| invalid("items", lang::get!("Check this value, quantity or rate.")))?;

    Ok(Totals {
        subtotal,
        discount_type: amounts.discount_type.to_owned(),
        discount_value,
        discount,
        tax_rate,
        tax,
        total,
        lines,
    })
}

fn read(value: &str, precision: u32) -> Option<i64> {
    money::parse(value, precision)
}

fn reject(index: usize, field: &str, precision: u32) -> laravel::Error {
    invalid(
        format!("items.{index}.{field}"),
        lang::get!(
            "Enter a non-negative number with up to :digits decimal places.",
            digits = precision
        ),
    )
}

fn reject_named(field: &str, precision: u32) -> laravel::Error {
    invalid(
        field,
        lang::get!(
            "Enter a non-negative number with up to :digits decimal places.",
            digits = precision
        ),
    )
}
