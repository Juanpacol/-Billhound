//! Fraud rules. They only raise flags.

mod bank_account;
mod duplicate;
mod unusual_amount;

use crate::{Flag, FraudLimits, InvoiceData, SupplierHistory};

/// Runs every rule. The history belongs to the supplier of `data` and must
/// not include the invoice being checked.
pub fn check_fraud(
    data: &InvoiceData,
    history: &SupplierHistory,
    limits: FraudLimits,
) -> Vec<Flag> {
    let past = &history.invoices;
    [
        duplicate::check(data, past),
        bank_account::check(data, past),
        unusual_amount::check(data, past, limits),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Shared by the tests of the rules.
#[cfg(test)]
mod test_data {
    use crate::{Currency, InvoiceData, InvoiceNumber, Money, SupplierTaxId};

    pub fn data(number: &str, minor_units: i64, currency: &str, date: &str) -> InvoiceData {
        InvoiceData {
            supplier_name: "Papelería Ejemplo".into(),
            supplier_tax_id: SupplierTaxId::new("B-00000001").unwrap(),
            invoice_number: InvoiceNumber::new(number).unwrap(),
            issue_date: date.parse().unwrap(),
            total: Money {
                minor_units,
                currency: Currency::new(currency).unwrap(),
            },
            bank_account: None,
        }
    }
}
