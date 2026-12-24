use laravel::db::{self, seeder};
use laravel::model::{create, update};
use laravel::str;
use laravel::time::{ToSpan, today};

use crate::billing::actions::{self, InvoiceData, PaymentData};
use crate::billing::calculator::Item;
use crate::models::{
    Customer, Invoice, Product, Role, Setting, USER_MORPH, User, sync_shield_permissions,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let config = laravel::config();
    let is_dev = matches!(config.app.env.as_str(), "local" | "testing");

    if !is_dev
        || Invoice::query().exists().await?
        || Product::query().exists().await?
        || Customer::query().exists().await?
    {
        return Err(laravel::Error::msg("Demo requires an empty local ledger."));
    }

    db::transaction(async |_| {
        sync_shield_permissions().await?;

        let owner_exists = User::query()
            .filter(User::is_owner.eq(Some(true)))
            .exists()
            .await?;

        if !owner_exists {
            let owner = create!(User {
                name: "Admin",
                email: "admin@admin.com",
                password: "DemoAdmin123!",
                is_owner: Some(true),
            })
            .await?;

            let role = match Role::first_where(Role::name.eq("super_admin")).await? {
                Some(role) => role,
                None => {
                    create!(Role {
                        name: "super_admin",
                        guard_name: "web",
                    })
                    .await?
                }
            };

            let role_id = role.id;
            let owner_id = owner.id;
            db::query!(
                "INSERT INTO model_has_roles (role_id, model_type, model_id) VALUES ({role_id}, {USER_MORPH}, {owner_id}) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }

        // Ensure only YER (default), SAR, and USD are seeded with default exchange rates.
        db::query!(
            "DELETE FROM currencies
             WHERE code NOT IN ('YER', 'SAR', 'USD')
               AND NOT EXISTS (SELECT 1 FROM invoices i WHERE i.currency = currencies.code)
               AND NOT EXISTS (SELECT 1 FROM products p WHERE p.currency = currencies.code)"
        )
        .delete()
        .await?;

        let core_currencies: &[(&str, &str, &str, i16, f64, bool)] = &[
            ("YER", "Yemeni Rial", "ر.ي", 0, 1.0, true),
            ("SAR", "Saudi Riyal", "ر.س", 2, 140.0, false),
            ("USD", "US Dollar", "$", 2, 530.0, false),
        ];
        for &(code, name, symbol, precision, rate, is_default) in core_currencies {
            db::query!(
                "INSERT INTO currencies (code, name, symbol, precision, exchange_rate, active, is_default, created_at, updated_at)
                 VALUES ({code}, {name}, {symbol}, {precision}, {rate}, true, {is_default}, NOW(), NOW())
                 ON CONFLICT (code) DO UPDATE
                 SET name = EXCLUDED.name,
                     symbol = EXCLUDED.symbol,
                     precision = EXCLUDED.precision,
                     exchange_rate = EXCLUDED.exchange_rate,
                     active = true,
                     is_default = EXCLUDED.is_default,
                     updated_at = NOW()"
            )
            .insert()
            .await?;
        }

        let mut settings = Setting::current().await?;
        let currency = "YER".to_owned();
        let terms = "Net 14 · خلال ١٤ يومًا";

        update!(settings {
            name: "Cedar Studio · استوديو الأرز",
            address: Some("14 Garden Lane"),
            email: Some("studio@example.org"),
            currency: currency.as_str(),
            terms: Some(terms),
            footer: Some("Thank you · شكراً لتعاملكم معنا"),
            tax_rate: 500,
        })
        .await?;

        let demos: &[(&str, &str, &str, &str, &str, &str, i64, bool, Option<(&str, &str)>)] = &[
            // (customer, product, kind, currency, qty, unit_price, product_price_minor, issue, payment(amount, method))
            ("River Street Café", "Menu design", "service", "YER", "2", "15000", 15_000, true, None),
            ("مكتبة النور", "تصميم غلاف", "service", "YER", "2", "10000", 10_000, true, Some(("21000", "bank"))),
            ("Juniper Works", "Art prints", "product", "SAR", "5", "120", 12_000, false, None),
            ("متجر الورد", "بطاقة هدية", "product", "SAR", "10", "50", 5_000, true, Some(("250", "cash"))),
            ("Maple & Co.", "Consultation", "service", "USD", "3", "100", 10_000, true, Some(("150", "card"))),
            ("شركة الأفق للتقنية", "تطوير موقع إلكتروني", "service", "USD", "1", "500", 50_000, true, None),
        ];

        let base_day = today();

        for (i, &(customer_name, product_name, kind, cur, qty, unit_price, product_price_minor, issue, payment)) in
            demos.iter().enumerate()
        {
            let customer = create!(Customer {
                name: customer_name,
                email: Some(format!("contact{i}@example.org")),
            })
            .await?;

            let product = create!(Product {
                name: product_name,
                unit: "pc",
                kind,
                currency: Some(cur.to_owned()),
                price: product_price_minor,
                sku: Some(format!("DEMO-{}", i + 1)),
            })
            .await?;

            let issue_date = if i == 0 {
                base_day - 20.days()
            } else {
                base_day - (5 - i as i64).days()
            };
            let due_date = if i == 0 {
                base_day - 6.days()
            } else {
                base_day + (10 + i as i64).days()
            };

            let invoice = actions::save(
                &InvoiceData {
                    token: str::uuid7(),
                    currency: cur.to_owned(),
                    customer_id: Some(customer.id),
                    issue_date,
                    due_date: Some(due_date),
                    notes: None,
                    terms: Some(terms.to_owned()),
                    items: vec![Item {
                        product_id: Some(product.id),
                        description: product.name.clone(),
                        unit: Some(product.unit.clone()),
                        quantity: qty.to_owned(),
                        price: unit_price.to_owned(),
                    }],
                    discount_type: "fixed".to_owned(),
                    discount_value: "0".to_owned(),
                    tax_rate: "5".to_owned(),
                    revision: None,
                },
                None,
                issue,
            )
            .await?;

            if let Some((amount, method)) = payment {
                actions::pay(
                    invoice.id,
                    &PaymentData {
                        token: str::uuid7(),
                        amount: amount.to_owned(),
                        date: base_day,
                        method: method.to_owned(),
                        reference: None,
                        notes: None,
                        paid_currency: None,
                        exchange_rate: None,
                    },
                )
                .await?;
            }
        }

        Ok(())
    })
    .await
}
