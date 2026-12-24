use crate::{Flag, InvoiceData, InvoiceStatus, PastInvoice};

/// Compares with the last approved invoice that has an account. Only an analyst
/// can make an account trusted, so an invoice in review or rejected does not
/// count.
pub fn check(data: &InvoiceData, past: &[PastInvoice]) -> Option<Flag> {
    let account = data.bank_account.as_ref()?;
    let (_, previous) = past
        .iter()
        .filter(|old| old.status == InvoiceStatus::Approved)
        .filter_map(|old| Some((old.decided_at, old.data.bank_account.as_ref()?)))
        .max_by_key(|(decided_at, _)| *decided_at)?;
    (account != previous).then(|| Flag::BankAccountChange {
        previous_account: previous.clone(),
    })
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;
    use crate::{
        BankAccount, FraudLimits, InvoiceId, SupplierHistory,
        fraud::{check_fraud, test_data},
    };

    /// Each invoice has its own number and date, so none is a duplicate.
    fn data(day: u32, account: Option<&str>) -> InvoiceData {
        InvoiceData {
            bank_account: account.map(|raw| BankAccount::new(raw).unwrap()),
            ..test_data::data(
                &format!("F-{day}"),
                100,
                "EUR",
                &format!("2026-01-{day:02}"),
            )
        }
    }

    fn approved(day: u32, account: Option<&str>, decided_at: i64) -> PastInvoice {
        PastInvoice {
            id: InvoiceId::random(),
            data: data(day, account),
            status: InvoiceStatus::Approved,
            decided_at: DateTime::from_timestamp(decided_at, 0),
        }
    }

    fn check_after(past: Vec<PastInvoice>, account: Option<&str>) -> Vec<Flag> {
        let history = SupplierHistory {
            version: 1,
            invoices: past,
        };
        check_fraud(&data(31, account), &history, FraudLimits::default())
    }

    fn change_from(account: &str) -> Vec<Flag> {
        vec![Flag::BankAccountChange {
            previous_account: BankAccount::new(account).unwrap(),
        }]
    }

    #[test]
    fn a_different_account_is_a_change() {
        let past = vec![approved(1, Some("ES11"), 1)];
        assert_eq!(check_after(past, Some("ES22")), change_from("ES11"));
    }

    #[test]
    fn the_same_account_written_in_another_way_is_not_a_change() {
        let past = vec![approved(1, Some("ES00 1111"), 1)];
        assert_eq!(check_after(past, Some("es00-1111")), []);
    }

    #[test]
    fn the_latest_decision_wins_over_the_latest_invoice() {
        let past = || vec![approved(1, Some("ES22"), 9), approved(2, Some("ES11"), 5)];
        assert_eq!(check_after(past(), Some("ES22")), []);
        assert_eq!(check_after(past(), Some("ES11")), change_from("ES22"));
    }

    #[test]
    fn only_an_approved_invoice_makes_an_account_trusted() {
        for status in [InvoiceStatus::InReview, InvoiceStatus::Rejected] {
            let other = |day| PastInvoice {
                status,
                ..approved(day, Some("ES22"), 9)
            };
            assert_eq!(check_after(vec![other(1)], Some("ES33")), [], "{status:?}");

            // Sending the new account twice does not hide the change.
            let past = vec![approved(1, Some("ES11"), 1), other(2)];
            assert_eq!(
                check_after(past, Some("ES22")),
                change_from("ES11"),
                "{status:?}"
            );
        }
    }

    #[test]
    fn an_approved_invoice_without_an_account_is_skipped() {
        let past = vec![approved(1, Some("ES11"), 1), approved(2, None, 2)];
        assert_eq!(check_after(past, Some("ES22")), change_from("ES11"));
        assert_eq!(check_after(vec![approved(1, None, 1)], Some("ES22")), []);
    }

    #[test]
    fn a_new_invoice_without_an_account_has_no_flag() {
        assert_eq!(check_after(vec![approved(1, Some("ES11"), 1)], None), []);
    }

    #[test]
    fn one_invoice_can_have_two_flags() {
        let past = vec![approved(31, Some("ES11"), 1)];
        let flags = check_after(past, Some("ES22"));
        assert!(matches!(
            flags[..],
            [Flag::Duplicate { .. }, Flag::BankAccountChange { .. }]
        ));
    }
}
