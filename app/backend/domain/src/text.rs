use std::fmt;

/// Keeps only letters and digits, in upper case.
fn clean(raw: &str) -> Option<String> {
    let text: String = raw
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect();
    (!text.is_empty()).then_some(text)
}

macro_rules! clean_text {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        pub struct $name(String);

        impl $name {
            /// Returns `None` when the text has no letters or digits.
            pub fn new(raw: &str) -> Option<Self> {
                clean(raw).map(Self)
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

clean_text!(
    /// Tax ID of a supplier. Two invoices with the same one share a supplier.
    SupplierTaxId
);
clean_text!(
    /// Number the supplier gave to the invoice.
    InvoiceNumber
);
clean_text!(
    /// Account where the supplier asks to be paid.
    BankAccount
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tax_id_ignores_spaces_punctuation_and_case() {
        let expected = SupplierTaxId::new("B12345678");
        assert!(expected.is_some());
        assert_eq!(SupplierTaxId::new(" b-12.345.678 "), expected);
    }

    #[test]
    fn invoice_number_ignores_spaces_punctuation_and_case() {
        let number = InvoiceNumber::new("fac-2026/001").unwrap();
        assert_eq!(number.as_str(), "FAC2026001");
    }

    #[test]
    fn bank_account_ignores_spaces_punctuation_and_case() {
        let account = BankAccount::new("es91 2100-0418 45").unwrap();
        assert_eq!(account.to_string(), "ES912100041845");
    }

    #[test]
    fn different_values_stay_different() {
        assert_ne!(InvoiceNumber::new("A-1"), InvoiceNumber::new("A-2"));
    }

    #[test]
    fn text_without_letters_or_digits_is_rejected() {
        assert_eq!(SupplierTaxId::new(""), None);
        assert_eq!(InvoiceNumber::new(" -/. "), None);
    }
}
