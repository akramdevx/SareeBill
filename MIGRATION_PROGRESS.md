# SareeBill Migration Progress

Migrating **InvoiceKit** (`/Users/akramghaleb/WebProjects/akramdevx/InvoiceKit`, Laravel + PHP + Filament) to **SareeBill** (Laravel for Rust 0.5.0 + Axum + Tokio + SQLx + PostgreSQL + Inertia v3 + React 19 + TypeScript + Tailwind CSS v4).

## Checkpoints

- [x] **Phase 0 — Audit & Discovery**
  - Inventoried entire InvoiceKit codebase (`app/`, `database/`, `routes/`, `resources/views/`, `lang/en/`, `lang/ar/`, `tests/`).
  - Verified SareeBill scaffold, `laravel-rust` 0.5.0 docs, PostgreSQL test runner (`cargo test` green).
  - Verified Rust `1.100.1` and Node `v22.23.5` toolchains.
- [x] **Phase 1 — Database Schema & Domain Core**
  - Migrations: `users.is_owner`, `settings`, `customers`, `products`, `invoices`, `invoice_items`, `payments`, `roles`, `model_has_roles`.
  - Exact integer arithmetic (`src/billing/money.rs`, `src/billing/calculator.rs`) with `i128` intermediate math matching PHP `bcmath`.
  - Models (`src/models/`): `User`, `Setting`, `Customer`, `Product`, `Invoice`, `InvoiceItem`, `Payment`, `Role`.
  - Billing transactional actions (`src/billing/actions.rs`): `save`, `duplicate`, `cancel`, `pay`, `reverse` with `FOR UPDATE` locking, idempotency tokens, optimistic revision check, and immutable issued invoices/payments.
  - Reporting & CSV export (`src/billing/report.rs`) with UTF-8 BOM and formula-injection escaping.
  - Translations (`lang/ar.json` using `laravel::lang::get!`) covering full `en` and `ar` strings from InvoiceKit.
- [x] **Phase 2 — Authentication, Authorization & Console Commands**
  - Session login/logout & profile management (`src/http/handlers/auth.rs`).
  - Owner authorization middleware & policies (`is_owner`).
  - `invoice:owner` console command (`src/console/owner.rs`).
  - Locale switching (session for guests, `settings.locale` for authenticated owner).
  - Seeders (`database/seeders/mod.rs`).
- [x] **Phase 3 — HTTP Handlers & Routes**
  - Dashboard (KPIs, 14-day sales/collections trend, overdue invoices, recent invoices).
  - Invoices (index with status/customer/search filters, create, store, edit, update, issue, duplicate, cancel, pay, preview, pdf).
  - Customers (index with outstanding balance, create, store, edit, update + invoice history).
  - Products & Services (index with type/active filters, create, store, edit, update).
  - Payments (index with method/reversed filters, reverse).
  - Reports (sales, paid, open, balances, payments + CSV download).
  - Users & Roles (owner-only CRUD, cannot delete owner).
  - Settings (business details, logo upload, defaults, currency locking).
  - Printable invoice HTML (`a4`, `80mm`, `58mm`, `en`/`ar`) and PDF rendering via Chromium.
- [ ] **Phase 4 — React + TypeScript + Tailwind Frontend**
  - App shell with RTL/LTR support, sidebar groups (Invoicing / Administration), theme toggle, language switch.
  - Login & Profile pages.
  - Dashboard page with KPI cards, 14-day SVG trend chart, overdue table, recent invoices table.
  - Invoices pages (List, Create/Edit draft with live totals & product/customer selectors, Issued view with payment/cancel/duplicate/preview actions).
  - Customers pages (List, Create, Edit with invoice history & balance).
  - Products pages (List, Create, Edit).
  - Payments page (List with reverse modal).
  - Reports page (filter form, table, pagination, CSV export link).
  - Users & Roles pages (List, Create, Edit, Delete).
  - Settings page (seller details, logo upload, defaults, currency lock).
- [ ] **Phase 5 — Verification, Tests & Production Readiness**
  - Unit tests: arithmetic, rounding, precision (0/2/3 decimals), CSV formula sanitization.
  - Feature tests: auth, owner guard, customers, products, invoice lifecycle (draft/update/issue/duplicate/cancel/immutability), payments (partial/full/overpay/reverse/idempotency), reports & CSV, settings & currency lock, users & roles, printable document preview.
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
  - `npm run types:check`, `npm run check`, `npm run build`.
  - Documentation (`README.md`, `Dockerfile`, `compose.yaml`).
