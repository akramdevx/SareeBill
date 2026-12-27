use app::billing::actions::{self, InvoiceData, PaymentData};
use app::billing::calculator::{self, Amounts, Item};
use app::models::{Invoice, Payment, Setting};
use laravel::model::update;
use laravel::str::uuid;
use laravel::testing::prelude::*;
use laravel::time::today;

#[laravel::test]
fn calculator_handles_zero_two_and_three_decimal_currencies() {
    let items = vec![Item {
        product_id: None,
        description: "Widget".to_owned(),
        unit: Some("pc".to_owned()),
        quantity: "2.5".to_owned(),
        price: "100".to_owned(),
    }];

    // 0 decimals (JPY)
    let jpy = calculator::calculate(
        &Amounts {
            items: &items,
            discount_type: "percent",
            discount_value: "10",
            tax_rate: "8",
        },
        0,
    )
    .unwrap();
    assert_eq!(jpy.subtotal, 250);
    assert_eq!(jpy.discount, 25);
    assert_eq!(jpy.tax, 18);
    assert_eq!(jpy.total, 243);

    // 2 decimals (USD)
    let usd = calculator::calculate(
        &Amounts {
            items: &[Item {
                product_id: None,
                description: "Service".to_owned(),
                unit: Some("hr".to_owned()),
                quantity: "1.5".to_owned(),
                price: "33.33".to_owned(),
            }],
            discount_type: "fixed",
            discount_value: "5.00",
            tax_rate: "10",
        },
        2,
    )
    .unwrap();
    assert_eq!(usd.subtotal, 5000);
    assert_eq!(usd.discount, 500);
    assert_eq!(usd.tax, 450);
    assert_eq!(usd.total, 4950);

    // 3 decimals (KWD)
    let kwd = calculator::calculate(
        &Amounts {
            items: &[Item {
                product_id: None,
                description: "Part".to_owned(),
                unit: Some("pc".to_owned()),
                quantity: "3".to_owned(),
                price: "1.255".to_owned(),
            }],
            discount_type: "fixed",
            discount_value: "0.015",
            tax_rate: "0",
        },
        3,
    )
    .unwrap();
    assert_eq!(kwd.subtotal, 3765);
    assert_eq!(kwd.discount, 15);
    assert_eq!(kwd.total, 3750);
}

#[laravel::test]
async fn issued_invoices_are_immutable_and_idempotency_is_enforced(_app: Application) {
    let settings = Setting::current().await.unwrap();
    let day = today();
    let invoice_token = uuid();

    let data = InvoiceData {
        token: invoice_token,
        currency: settings.currency.clone(),
        customer_id: None,
        issue_date: day,
        due_date: None,
        notes: None,
        terms: None,
        items: vec![Item {
            product_id: None,
            description: "Item".to_owned(),
            unit: Some("pc".to_owned()),
            quantity: "1".to_owned(),
            price: "100.00".to_owned(),
        }],
        discount_type: "fixed".to_owned(),
        discount_value: "0".to_owned(),
        tax_rate: "0".to_owned(),
        revision: None,
    };

    // Replaying the same token returns the exact same invoice.
    let first = actions::save(&data, None, true).await.unwrap();
    let replayed = actions::save(&data, None, true).await.unwrap();
    assert_eq!(first.id, replayed.id);
    assert_eq!(first.number, replayed.number);
    assert_eq!(Invoice::query().count().await.unwrap(), 1);

    // Direct model mutation on an issued invoice is blocked by hooks.
    let mut issued = Invoice::find_or_fail(first.id).await.unwrap();
    assert!(update!(issued { notes: Some("tamper") }).await.is_err());

    // Overpayment is rejected.
    let overpay = actions::pay(
        first.id,
        &PaymentData {
            token: uuid(),
            amount: "100.01".to_owned(),
            date: day,
            method: "cash".to_owned(),
            reference: None,
            notes: None,
            paid_currency: None,
            exchange_rate: None,
        },
    )
    .await;
    assert!(overpay.is_err());

    // Valid payment is idempotent on replay.
    let pay_token = uuid();
    let payment_data = PaymentData {
        token: pay_token,
        amount: "100.00".to_owned(),
        date: day,
        method: "bank".to_owned(),
        reference: Some("TX-1".to_owned()),
        notes: None,
        paid_currency: None,
        exchange_rate: None,
    };
    let p1 = actions::pay(first.id, &payment_data).await.unwrap();
    let p2 = actions::pay(first.id, &payment_data).await.unwrap();
    assert_eq!(p1.id, p2.id);
    assert_eq!(Payment::query().count().await.unwrap(), 1);

    // Cannot cancel an invoice with collected payments.
    assert!(actions::cancel(first.id, "Too late").await.is_err());

    // Reversing allows cancellation again.
    actions::reverse(p1.id, "Refunded").await.unwrap();
    let cancelled = actions::cancel(first.id, "Cancelled after refund").await.unwrap();
    assert!(cancelled.cancelled_at.is_some());
}
