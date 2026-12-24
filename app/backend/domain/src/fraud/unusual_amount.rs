use crate::{Flag, FraudLimits, InvoiceData, InvoiceStatus, Money, PastInvoice};

/// Compares the total with the median of the approved invoices in the same
/// currency. A total of exactly the limit raises nothing.
pub fn check(data: &InvoiceData, past: &[PastInvoice], limits: FraudLimits) -> Option<Flag> {
    let mut amounts: Vec<i128> = past
        .iter()
        .filter(|old| old.status == InvoiceStatus::Approved)
        .filter(|old| old.data.total.currency == data.total.currency)
        .map(|old| old.data.total.minor_units.into())
        .collect();
    if amounts.len() < limits.min_approved_invoices as usize {
        return None;
    }
    amounts.sort_unstable();

    // With an odd count, both are the same amount. The median is half of
    // their sum, so compare with twice the total to avoid rounding.
    let count = amounts.len();
    let middle_sum = amounts.get(count.checked_sub(1)? / 2)? + amounts.get(count / 2)?;
    let limit = middle_sum * i128::from(limits.times_median);
    if i128::from(data.total.minor_units) * 2 <= limit {
        return None;
    }
    Some(Flag::UnusualAmount {
        median: Money {
            // Only to show it, so it can lose half a hundredth.
            minor_units: (middle_sum / 2).try_into().ok()?,
            currency: data.total.currency.clone(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Currency, InvoiceId, SupplierHistory,
        fraud::{check_fraud, test_data},
    };

    /// Each day gives another number and date, so none is a duplicate.
    fn data(day: usize, minor_units: i64, currency: &str) -> InvoiceData {
        let date = format!("2026-01-{day:02}");
        test_data::data(&format!("F-{day}"), minor_units, currency, &date)
    }

    fn approved(amounts: &[i64]) -> Vec<PastInvoice> {
        (1..)
            .zip(amounts)
            .map(|(day, amount)| PastInvoice {
                id: InvoiceId::random(),
                data: data(day, *amount, "EUR"),
                status: InvoiceStatus::Approved,
                decided_at: None,
            })
            .collect()
    }

    fn check_after(past: Vec<PastInvoice>, total: i64) -> Vec<Flag> {
        let history = SupplierHistory {
            version: 1,
            invoices: past,
        };
        check_fraud(&data(31, total, "EUR"), &history, FraudLimits::default())
    }

    fn unusual(median: i64) -> Vec<Flag> {
        vec![Flag::UnusualAmount {
            median: Money {
                minor_units: median,
                currency: Currency::new("EUR").unwrap(),
            },
        }]
    }

    #[test]
    fn only_more_than_three_times_the_median_is_unusual() {
        // Not in order, and the average is much higher than the median.
        let past = || approved(&[90, 5000, 100, 110, 80]);
        assert_eq!(check_after(past(), 300), []);
        assert_eq!(check_after(past(), 301), unusual(100));
    }

    #[test]
    fn an_even_count_uses_the_two_middle_amounts() {
        // The median is 100.5, so the limit is 301.5.
        let past = || approved(&[1, 1, 100, 101, 900, 900]);
        assert_eq!(check_after(past(), 301), []);
        assert_eq!(check_after(past(), 302), unusual(100));
    }

    #[test]
    fn the_rule_needs_five_approved_invoices() {
        assert_eq!(check_after(approved(&[100; 4]), 9999), []);
        assert_eq!(check_after(approved(&[100; 5]), 9999), unusual(100));
    }

    #[test]
    fn other_statuses_and_currencies_do_not_count() {
        for status in [InvoiceStatus::InReview, InvoiceStatus::Rejected] {
            let mut past = approved(&[100; 5]);
            past[0].status = status;
            assert_eq!(check_after(past, 9999), [], "{status:?}");
        }
        let mut past = approved(&[100; 5]);
        past[0].data = data(1, 100, "USD");
        assert_eq!(check_after(past, 9999), []);
    }

    #[test]
    fn the_largest_amounts_do_not_overflow() {
        assert_eq!(check_after(approved(&[i64::MAX; 5]), i64::MAX), []);
        assert_eq!(check_after(approved(&[1; 5]), i64::MAX), unusual(1));
    }

    #[test]
    fn the_limits_can_change() {
        let limits = FraudLimits {
            times_median: 2,
            min_approved_invoices: 1,
        };
        let past = approved(&[100]);
        assert_eq!(check(&data(31, 200, "EUR"), &past, limits), None);
        assert!(check(&data(31, 201, "EUR"), &past, limits).is_some());

        let none_needed = FraudLimits {
            min_approved_invoices: 0,
            ..limits
        };
        assert_eq!(check(&data(31, 201, "EUR"), &[], none_needed), None);
    }
}
