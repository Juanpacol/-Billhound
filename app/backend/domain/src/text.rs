use std::{
    fmt,
    hash::{Hash, Hasher},
};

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
        ///
        /// It keeps the original text to show and a clean one to compare, so
        /// two values are equal when only spaces, punctuation or case differ.
        #[derive(Debug, Clone)]
        pub struct $name {
            original: String,
            clean: String,
        }

        impl $name {
            /// Returns `None` when the text has no letters or digits.
            pub fn new(raw: &str) -> Option<Self> {
                Some(Self {
                    clean: clean(raw)?,
                    original: raw.trim().to_owned(),
                })
            }

            /// As the supplier wrote it. Show and save this one.
            pub fn original(&self) -> &str {
                &self.original
            }

            /// Only letters and digits, in upper case. Search with this one.
            pub fn clean(&self) -> &str {
                &self.clean
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.clean == other.clean
            }
        }

        impl Eq for $name {}

        impl Hash for $name {
            fn hash<H: Hasher>(&self, state: &mut H) {
                self.clean.hash(state);
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.original)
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
    use std::collections::HashSet;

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
        assert_eq!(number.clean(), "FAC2026001");
    }

    #[test]
    fn bank_account_ignores_spaces_punctuation_and_case() {
        let account = BankAccount::new("es91 2100-0418 45").unwrap();
        assert_eq!(account.clean(), "ES912100041845");
    }

    #[test]
    fn the_original_text_is_kept_to_show_it() {
        let number = InvoiceNumber::new(" fac-2026/001 ").unwrap();
        assert_eq!(number.original(), "fac-2026/001");
        assert_eq!(number.to_string(), "fac-2026/001");
    }

    #[test]
    fn equal_values_have_the_same_hash() {
        let values = [
            InvoiceNumber::new("F-101").unwrap(),
            InvoiceNumber::new("f101").unwrap(),
        ];
        assert_eq!(HashSet::from(values).len(), 1);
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
