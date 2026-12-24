# SareeBill

A lightweight, open-source invoicing application built with **Laravel for Rust** (`axum`, `tokio`, `sqlx`, PostgreSQL) and **Inertia v3 + React 19 + TypeScript + Tailwind CSS v4**.

Migrated from InvoiceKit with exact integer minor-unit arithmetic (`i128` intermediates), immutable issued invoices & payments, bilingual English/Arabic UI (LTR/RTL), thermal receipt & A4 printing, and Chromium PDF export.

## Features

- **Exact Money & Tax Engine**: 0/2/3 decimal currencies (`JPY`, `USD`, `KWD`, etc.), half-up rounding, fixed or percentage discounts, and tax calculation with no floating-point drift.
- **Immutable Ledger**: Issued invoices and payments cannot be modified or deleted. Supports draft editing with optimistic revision checks, idempotency tokens, invoice cancellation (when unpaid), and payment reversal.
- **Owner-Only Access**: Single business owner (`is_owner = true`) created via `invoice:owner`. Staff accounts are managed under Users & Roles.
- **Bilingual EN / AR (RTL/LTR)**: Arabic default with live switching (`POST /locale`), persisted in `settings.locale` for the owner and session for guests.
- **Reports & CSV Export**: Sales, paid, open, customer balances, and payment history reports with UTF-8 BOM CSV export and spreadsheet formula sanitization.
- **Printing & PDF**: Printable HTML for `A4`, `80mm`, and `58mm` thermal receipts with strict CSP headers, embedded logo data URIs, and headless Chromium PDF rendering via `CHROME_PATH`.

## Local Development

### Prerequisites
- Rust `1.99+`
- Node `22+`
- PostgreSQL `16+`
- Optional: Chromium / Chrome for PDF export (`CHROME_PATH=/path/to/chromium`)

### Setup

```bash
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- invoice:owner   # Create the single business owner account
```

To load the optional demo dataset (local/testing only, requires an empty ledger):

```bash
cargo run -- db:seed
```

Start the dev server and Vite frontend:

```bash
npm install
npm run dev
```

## Verification Commands

```bash
# Rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Frontend
npm run types:check
npm run check
npm run build
```

## Docker Deployment

```bash
export APP_KEY="$(openssl rand -base64 32)"
docker compose up -d --build
docker compose exec app sareebill invoice:owner
```

The application listens on `http://localhost:8000` and runs pending migrations automatically on startup.

## License

MIT
