//! Use cases, and the ports they need from outside.

pub mod correct_invoice;
pub mod create_invoice;
pub mod decide_invoice;
pub mod get_invoice;
pub mod list_invoices;
pub mod ports;
pub mod process_invoice;

mod error;

pub use error::AppError;

/// How many times to repeat the fraud check when the history changes.
const MAX_REPEATS: u32 = 3;
