<div align="center">
  <img src="public/brand/sareebill.svg" alt="SareeBill" width="112" />

  <h1>SareeBill</h1>

  <p>
    A fast, lightweight, open-source invoicing application built with
    <strong>Laravel for Rust</strong> (<code>axum</code>, <code>tokio</code>, <code>sqlx</code>, PostgreSQL)
    and <strong>Inertia v3 + React 19 + TypeScript + Tailwind CSS v4</strong>.
  </p>

  <p>
    Built by <a href="https://akramdev.com"><strong>akramdev</strong></a>
  </p>
</div>

---

## Features

- **Exact Money & Tax Engine**: Supports 0/2/3 decimal currencies (`YER`, `SAR`, `USD`, `JPY`, `KWD`, etc.), half-up rounding, fixed or percentage discounts, and exact integer minor-unit arithmetic (`i128` intermediates) with no floating-point drift.
- **Multi-Currency & Exchange Rates**: Manage active currencies, default currency, and historical exchange rates with unified converted totals on reports.
- **Immutable Ledger**: Issued invoices and payments cannot be modified or deleted. Supports draft editing with optimistic revision checks, idempotency tokens, invoice cancellation (when unpaid), and payment reversal.
- **Role-Based Access Control (Shield)**: Single protected business owner (`is_owner = true`) created via `invoice:owner`, plus customizable roles and granular permissions enforced across routes, global search, and sidebar navigation.
- **Bilingual EN / AR (RTL/LTR)**: Seamless Arabic & English switching (`POST /locale`), persisted in `settings.locale` for the owner and session for guests.
- **Reports & CSV Export**: Sales, paid, open, customer balances, and payment history reports with UTF-8 BOM CSV export and spreadsheet formula sanitization.
- **Printing & PDF Export**: Printable HTML for `A4`, `80mm`, and `58mm` thermal receipts with strict CSP headers, embedded logo data URIs, and headless Chromium PDF rendering via `CHROME_PATH`.
- **Global Quick Search (`⌘K`)**: Instant permission-scoped search across invoices, customers, products, payments, and navigation pages.

## Screenshots

### Dashboard
![Dashboard](docs/screenshots/dashboard.png)

### Invoices
![Invoices](docs/screenshots/invoices.png)

### Reports & Unified Totals
![Reports](docs/screenshots/reports.png)

### Roles & Permissions
![Roles & Permissions](docs/screenshots/roles.png)

### Exchange Rates
![Exchange Rates](docs/screenshots/exchange-rates.png)

### Sign In
![Sign In](docs/screenshots/login.png)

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

To load the optional demo dataset (requires `APP_ENV=local` and an empty ledger):

```bash
cargo run -- db:seed
```

For load testing on a migrated local database with an active currency:

```bash
cargo run -- invoice:load-sample
```

The command fills up to 10 batches of 100,000 linked records each and skips
batches already loaded. The full dataset has 100,000 customers, 50,000 products,
350,000 invoices, 350,000 invoice items, and 150,000 payments. It does this
without changing existing records. The sample uses synthetic email addresses and
reserves the `SB-LOAD-` prefix for test SKUs, invoice numbers, and payment references.

Install frontend dependencies and start the dev server:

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

## Author

**akramdev** — [akramdev.com](https://akramdev.com)

## License

MIT
