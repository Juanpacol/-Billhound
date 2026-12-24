//! Invented invoices for local work, one or more in every status.

use billhound_domain::{
    AnalysisInfo, BankAccount, Currency, Decision, DuplicateReason, FailureReason, Flag,
    FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceNumber, InvoiceStatus, Money, Outcome,
    ReadInfo, SupplierTaxId,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use uuid::Uuid;

const OLD_ACCOUNT: &str = "ES00 1111 2222 3333 4444";
const NEW_ACCOUNT: &str = "ES00 9999 8888 7777 6666";

pub fn invoices() -> Vec<Invoice> {
    let now = Utc::now();

    let mut approved = reviewed(1, now - Duration::days(9), papeleria("F-101", OLD_ACCOUNT));
    decide(&mut approved, Outcome::Approved);

    let mut duplicate = reviewed(2, now - Duration::days(2), papeleria("F-101", OLD_ACCOUNT));
    duplicate.flags = vec![Flag::Duplicate {
        matching_invoice: approved.id,
        reason: DuplicateReason::SameNumber,
    }];

    let mut new_account = reviewed(3, now - Duration::days(1), papeleria("F-102", NEW_ACCOUNT));
    new_account.data.as_mut().unwrap().issue_date = date(20);
    new_account.flags = vec![Flag::BankAccountChange {
        previous_account: BankAccount::new(OLD_ACCOUNT).unwrap(),
    }];

    let mut rejected = reviewed(4, now - Duration::days(5), cleaning());
    decide(&mut rejected, Outcome::Rejected);

    let mut failed = pending(5, now - Duration::hours(3));
    failed.status = InvoiceStatus::Failed;
    failed.failure = Some(FailureReason::Unreadable);

    let waiting = pending(6, now - Duration::minutes(1));

    vec![approved, duplicate, new_account, rejected, failed, waiting]
}

fn pending(number: u128, created_at: DateTime<Utc>) -> Invoice {
    let id = InvoiceId(Uuid::from_u128(number));
    Invoice::pending(id, format!("invoice-{number}.pdf"), created_at)
}

fn reviewed(number: u128, created_at: DateTime<Utc>, data: InvoiceData) -> Invoice {
    let mut invoice = pending(number, created_at);
    invoice.status = InvoiceStatus::InReview;
    invoice.data = Some(data);
    invoice.analysis = Some(AnalysisInfo {
        read: ReadInfo {
            model: "sample".into(),
            prompt_version: "1".into(),
            input_tokens: 1200,
            output_tokens: 150,
        },
        limits: FraudLimits {
            times_median: 3,
            min_approved_invoices: 5,
        },
    });
    invoice
}

fn decide(invoice: &mut Invoice, outcome: Outcome) {
    invoice.status = match outcome {
        Outcome::Approved => InvoiceStatus::Approved,
        Outcome::Rejected => InvoiceStatus::Rejected,
    };
    invoice.decision = Some(Decision {
        outcome,
        analyst: "sample-analyst".into(),
        note: None,
        decided_at: invoice.created_at + Duration::hours(1),
    });
}

fn papeleria(number: &str, account: &str) -> InvoiceData {
    InvoiceData {
        supplier_name: "Papelería Ejemplo".into(),
        supplier_tax_id: SupplierTaxId::new("B-00000001").unwrap(),
        invoice_number: InvoiceNumber::new(number).unwrap(),
        issue_date: date(1),
        total: money(121_000, "EUR"),
        bank_account: BankAccount::new(account),
    }
}

fn cleaning() -> InvoiceData {
    InvoiceData {
        supplier_name: "Sample Cleaning Ltd".into(),
        supplier_tax_id: SupplierTaxId::new("GB-00000002").unwrap(),
        invoice_number: InvoiceNumber::new("INV-7").unwrap(),
        issue_date: date(3),
        total: money(45_050, "GBP"),
        bank_account: None,
    }
}

fn money(minor_units: i64, currency: &str) -> Money {
    Money {
        minor_units,
        currency: Currency::new(currency).unwrap(),
    }
}

fn date(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
}
