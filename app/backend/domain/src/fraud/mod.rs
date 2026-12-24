//! Fraud rules. They only raise flags.

mod duplicate;

use crate::{Flag, InvoiceData, SupplierHistory};

/// Runs every rule. The history belongs to the supplier of `data` and must
/// not include the invoice being checked.
pub fn check_fraud(data: &InvoiceData, history: &SupplierHistory) -> Vec<Flag> {
    duplicate::check(data, &history.invoices)
        .into_iter()
        .collect()
}
