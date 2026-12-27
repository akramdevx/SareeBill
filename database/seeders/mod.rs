use laravel::db::{self, seeder};
use laravel::model::{create, update};
use laravel::str;
use laravel::time::{ToSpan, today};

use crate::billing::actions::{self, InvoiceData, PaymentData};
use crate::billing::calculator::Item;
use crate::models::{Customer, Invoice, Product, Role, Setting, USER_MORPH, User, sync_shield_permissions};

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

        struct DemoInvoice<'a> {
            customer: &'a str,
            product: &'a str,
            kind: &'a str,
            currency: &'a str,
            qty: &'a str,
            unit_price: &'a str,
            product_price_minor: i64,
            issue: bool,
            payment: Option<(&'a str, &'a str)>,
        }

        let demos = [
            DemoInvoice {
                customer: "River Street Café",
                product: "Menu design",
                kind: "service",
                currency: "YER",
                qty: "2",
                unit_price: "15000",
                product_price_minor: 15_000,
                issue: true,
                payment: None,
            },
            DemoInvoice {
                customer: "مكتبة النور",
                product: "تصميم غلاف",
                kind: "service",
                currency: "YER",
                qty: "2",
                unit_price: "10000",
                product_price_minor: 10_000,
                issue: true,
                payment: Some(("21000", "bank")),
            },
            DemoInvoice {
                customer: "Juniper Works",
                product: "Art prints",
                kind: "product",
                currency: "SAR",
                qty: "5",
                unit_price: "120",
                product_price_minor: 12_000,
                issue: false,
                payment: None,
            },
            DemoInvoice {
                customer: "متجر الورد",
                product: "بطاقة هدية",
                kind: "product",
                currency: "SAR",
                qty: "10",
                unit_price: "50",
                product_price_minor: 5_000,
                issue: true,
                payment: Some(("250", "cash")),
            },
            DemoInvoice {
                customer: "Maple & Co.",
                product: "Consultation",
                kind: "service",
                currency: "USD",
                qty: "3",
                unit_price: "100",
                product_price_minor: 10_000,
                issue: true,
                payment: Some(("150", "card")),
            },
            DemoInvoice {
                customer: "شركة الأفق للتقنية",
                product: "تطوير موقع إلكتروني",
                kind: "service",
                currency: "USD",
                qty: "1",
                unit_price: "500",
                product_price_minor: 50_000,
                issue: true,
                payment: None,
            },
        ];

        let base_day = today();

        for (i, demo) in demos.iter().enumerate() {
            let customer = create!(Customer {
                name: demo.customer,
                email: Some(format!("contact{i}@example.org")),
            })
            .await?;

            let product = create!(Product {
                name: demo.product,
                unit: "pc",
                kind: demo.kind,
                currency: Some(demo.currency.to_owned()),
                price: demo.product_price_minor,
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
                    currency: demo.currency.to_owned(),
                    customer_id: Some(customer.id),
                    issue_date,
                    due_date: Some(due_date),
                    notes: None,
                    terms: Some(terms.to_owned()),
                    items: vec![Item {
                        product_id: Some(product.id),
                        description: product.name.clone(),
                        unit: Some(product.unit.clone()),
                        quantity: demo.qty.to_owned(),
                        price: demo.unit_price.to_owned(),
                    }],
                    discount_type: "fixed".to_owned(),
                    discount_value: "0".to_owned(),
                    tax_rate: "5".to_owned(),
                    revision: None,
                },
                None,
                demo.issue,
            )
            .await?;

            if let Some((amount, method)) = demo.payment {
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
