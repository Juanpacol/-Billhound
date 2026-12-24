//! Checks on what the model read.

use chrono::NaiveDate;

use crate::{
    BankAccount, Currency, ExtractedInvoice, InvoiceData, InvoiceNumber, Money, SupplierTaxId,
};

impl InvoiceData {
    /// Returns `None` if a required field is missing or wrong. Only the bank
    /// account is optional. It never guesses a value.
    pub fn from_extracted(extracted: &ExtractedInvoice) -> Option<Self> {
        Some(Self {
            supplier_name: name(extracted.supplier_name.as_deref()?)?,
            supplier_tax_id: SupplierTaxId::new(extracted.supplier_tax_id.as_deref()?)?,
            invoice_number: InvoiceNumber::new(extracted.invoice_number.as_deref()?)?,
            issue_date: date(extracted.issue_date.as_deref()?)?,
            total: Money {
                minor_units: hundredths(extracted.total.as_deref()?)?,
                currency: Currency::new(extracted.currency.as_deref()?)?,
            },
            bank_account: extracted.bank_account.as_deref().and_then(BankAccount::new),
        })
    }
}

fn name(raw: &str) -> Option<String> {
    let name = raw.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Accepts only a real date written like 2026-01-31.
fn date(raw: &str) -> Option<NaiveDate> {
    let raw = raw.trim();
    let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok()?;
    // The parser also accepts 2026-1-31, so compare with the exact form.
    (date.to_string() == raw).then_some(date)
}

/// Turns 1234.56 into 123456. Accepts only digits with up to two decimals, and
/// a total above zero. It uses whole numbers, because floating point numbers
/// cannot hold every amount exactly.
fn hundredths(raw: &str) -> Option<i64> {
    let raw = raw.trim();
    let (units, decimals) = match raw.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (raw, ""),
    };
    let only_digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if units.is_empty() || decimals.len() > 2 || !only_digits(units) || !only_digits(decimals) {
        return None;
    }
    // Both 5 and 50 after the point mean 50 hundredths.
    let total = format!("{units}{decimals:0<2}").parse().ok()?;
    (total > 0).then_some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extracted() -> ExtractedInvoice {
        ExtractedInvoice {
            supplier_name: Some(" Papelería Ejemplo ".into()),
            supplier_tax_id: Some("B-00000001".into()),
            invoice_number: Some("F-101".into()),
            issue_date: Some("2026-01-31".into()),
            total: Some("1234.56".into()),
            currency: Some("eur".into()),
            bank_account: Some("ES00 1111 2222".into()),
        }
    }

    #[test]
    fn a_complete_invoice_is_valid() {
        let data = InvoiceData::from_extracted(&extracted()).unwrap();
        assert_eq!(data.supplier_name, "Papelería Ejemplo");
        assert_eq!(data.supplier_tax_id.original(), "B-00000001");
        assert_eq!(data.invoice_number.original(), "F-101");
        assert_eq!(data.issue_date.to_string(), "2026-01-31");
        assert_eq!(data.total.minor_units, 123_456);
        assert_eq!(data.total.currency.as_str(), "EUR");
        assert_eq!(data.bank_account.unwrap().original(), "ES00 1111 2222");
    }

    #[test]
    fn every_field_except_the_bank_account_is_required() {
        type Field = fn(&mut ExtractedInvoice) -> &mut Option<String>;
        let required: [Field; 6] = [
            |e| &mut e.supplier_name,
            |e| &mut e.supplier_tax_id,
            |e| &mut e.invoice_number,
            |e| &mut e.issue_date,
            |e| &mut e.total,
            |e| &mut e.currency,
        ];
        for (index, field) in required.into_iter().enumerate() {
            for value in [None, Some("  ".to_owned())] {
                let mut extracted = extracted();
                *field(&mut extracted) = value;
                let data = InvoiceData::from_extracted(&extracted);
                assert_eq!(data, None, "field {index}");
            }
        }
    }

    #[test]
    fn an_invoice_without_a_bank_account_is_valid() {
        for value in [None, Some("".to_owned()), Some(" - ".to_owned())] {
            let mut extracted = extracted();
            extracted.bank_account = value;
            let data = InvoiceData::from_extracted(&extracted).unwrap();
            assert_eq!(data.bank_account, None);
        }
    }

    #[test]
    fn a_date_is_real_and_has_one_form() {
        assert!(date("2028-02-29").is_some());
        for raw in [
            "2026-02-29",
            "2026-13-01",
            "31/01/2026",
            "2026-1-31",
            "2026-01-31T00:00:00",
        ] {
            assert_eq!(date(raw), None, "{raw}");
        }
    }

    #[test]
    fn a_total_becomes_hundredths() {
        for (raw, expected) in [
            ("1234.56", 123_456),
            ("1234.5", 123_450),
            ("1234.05", 123_405),
            ("1234", 123_400),
            ("0.01", 1),
            // As floating point numbers, these times 100 give 28.999... and
            // 114.999..., and lose one hundredth.
            ("0.29", 29),
            ("1.15", 115),
            ("92233720368547758.07", i64::MAX),
        ] {
            assert_eq!(hundredths(raw), Some(expected), "{raw}");
        }
    }

    #[test]
    fn a_wrong_total_is_rejected() {
        for raw in [
            "0",
            "0.00",
            "-5",
            "+5",
            "1.234",
            "1.230",
            "1,234.56",
            "1234,56",
            "1.234.56",
            "12.",
            ".50",
            ".",
            "1e3",
            "12 34",
            "€12",
            "NaN",
            "١٢",
            // One hundredth more than the largest number that fits.
            "92233720368547758.08",
        ] {
            assert_eq!(hundredths(raw), None, "{raw}");
        }
    }
}
