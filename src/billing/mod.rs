//! The invoicing domain: money arithmetic, invoice totals, the billing actions that keep the
//! ledger consistent, and the reports.
pub mod actions;
pub mod calculator;
pub mod document;
pub mod money;
pub mod report;

use laravel::validation::InvalidInput;

/// An error on a form field, which the page shows next to that field.
pub fn invalid(field: impl Into<String>, message: String) -> laravel::Error {
    let mut errors = InvalidInput::new();

    errors.add(field.into(), message);
    errors.into()
}
