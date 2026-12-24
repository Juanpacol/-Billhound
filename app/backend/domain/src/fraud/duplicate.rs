use crate::{DuplicateReason, Flag, InvoiceData, PastInvoice};

/// Raises one flag at most. The same number wins, then the oldest match. Every
/// past invoice counts, even a rejected one.
pub fn check(data: &InvoiceData, past: &[PastInvoice]) -> Option<Flag> {
    let same_number = |old: &&PastInvoice| old.data.invoice_number == data.invoice_number;
    let same_amount_and_date =
        |old: &&PastInvoice| old.data.total == data.total && old.data.issue_date == data.issue_date;

    // The history is oldest first, so find returns the oldest match.
    let (old, reason) = match past.iter().find(same_number) {
        Some(old) => (old, DuplicateReason::SameNumber),
        None => (
            past.iter().find(same_amount_and_date)?,
            DuplicateReason::SameAmountAndDate,
        ),
    };
    Some(Flag::Duplicate {
        matching_invoice: old.id,
        reason,
    })
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::{
        Currency, InvoiceId, InvoiceNumber, InvoiceStatus, Money, SupplierHistory, SupplierTaxId,
        fraud::check_fraud,
    };

    fn data(number: &str, minor_units: i64, currency: &str, date: &str) -> InvoiceData {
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

    /// Checks an invoice against the past ones. Their IDs are 1, 2, 3...
    fn check_after(past: &[InvoiceData], new: &InvoiceData) -> Vec<Flag> {
        let invoices = (1..)
            .zip(past)
            .map(|(id, data)| PastInvoice {
                id: InvoiceId(Uuid::from_u128(id)),
                data: data.clone(),
                status: InvoiceStatus::InReview,
                decided_at: None,
            })
            .collect();
        let history = SupplierHistory {
            version: 1,
            invoices,
        };
        check_fraud(new, &history)
    }

    fn duplicate_of(id: u128, reason: DuplicateReason) -> Vec<Flag> {
        vec![Flag::Duplicate {
            matching_invoice: InvoiceId(Uuid::from_u128(id)),
            reason,
        }]
    }

    #[test]
    fn the_same_number_is_a_duplicate() {
        let past = [data("F-101", 100, "EUR", "2026-01-01")];
        let new = data("f101", 999, "USD", "2026-02-02");
        let expected = duplicate_of(1, DuplicateReason::SameNumber);
        assert_eq!(check_after(&past, &new), expected);
    }

    #[test]
    fn the_same_amount_and_date_is_a_duplicate() {
        let past = [data("F-101", 100, "EUR", "2026-01-01")];
        let new = data("F-102", 100, "EUR", "2026-01-01");
        let expected = duplicate_of(1, DuplicateReason::SameAmountAndDate);
        assert_eq!(check_after(&past, &new), expected);
    }

    #[test]
    fn a_different_amount_currency_or_date_is_not_a_duplicate() {
        let past = [data("F-101", 100, "EUR", "2026-01-01")];
        for new in [
            data("F-102", 101, "EUR", "2026-01-01"),
            data("F-102", 100, "USD", "2026-01-01"),
            data("F-102", 100, "EUR", "2026-01-02"),
        ] {
            assert_eq!(check_after(&past, &new), [], "{new:?}");
        }
    }

    #[test]
    fn the_first_invoice_of_a_supplier_has_no_flag() {
        let new = data("F-101", 100, "EUR", "2026-01-01");
        assert_eq!(check_after(&[], &new), []);
    }

    #[test]
    fn the_same_number_wins_over_an_older_match() {
        let past = [
            data("F-101", 100, "EUR", "2026-01-01"),
            data("F-102", 200, "EUR", "2026-01-02"),
        ];
        let new = data("F-102", 100, "EUR", "2026-01-01");
        let expected = duplicate_of(2, DuplicateReason::SameNumber);
        assert_eq!(check_after(&past, &new), expected);
    }

    #[test]
    fn the_oldest_match_wins() {
        let old = data("F-101", 100, "EUR", "2026-01-01");
        let past = [old.clone(), old.clone()];
        let expected = duplicate_of(1, DuplicateReason::SameNumber);
        assert_eq!(check_after(&past, &old), expected);

        let new = data("F-102", 100, "EUR", "2026-01-01");
        let expected = duplicate_of(1, DuplicateReason::SameAmountAndDate);
        assert_eq!(check_after(&past, &new), expected);
    }

    #[test]
    fn a_rejected_invoice_still_counts() {
        let old = data("F-101", 100, "EUR", "2026-01-01");
        let past = [PastInvoice {
            id: InvoiceId(Uuid::from_u128(1)),
            data: old.clone(),
            status: InvoiceStatus::Rejected,
            decided_at: None,
        }];
        assert!(check(&old, &past).is_some());
    }
}
