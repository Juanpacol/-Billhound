//! Checks that the expected values in the fixtures agree with the rules.

use std::{collections::HashMap, fs, path::PathBuf};

use billhound_domain::{
    DuplicateReason, ExtractedInvoice, Flag, FraudLimits, InvoiceData, InvoiceId, InvoiceStatus,
    PastInvoice, SupplierHistory, fraud::check_fraud,
};
use chrono::{DateTime, Utc};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum Expected {
    InReview {
        language: String,
        data: Data,
        flags: Vec<ExpectedFlag>,
    },
    Failed {
        #[serde(rename = "language")]
        _language: String,
        failure: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    supplier_name: String,
    supplier_tax_id: String,
    invoice_number: String,
    issue_date: String,
    total: String,
    currency: String,
    bank_account: Option<String>,
}

#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum ExpectedFlag {
    Duplicate {
        matching_file: String,
        reason: String,
    },
    BankAccountChange {
        previous_account: String,
    },
    UnusualAmount {
        median: String,
    },
}

/// Every fixture by name, without the extension.
fn fixtures() -> HashMap<String, Expected> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../fixtures");
    let mut fixtures = HashMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let pdf = fs::read(path.with_extension("pdf")).unwrap();
            assert!(pdf.starts_with(b"%PDF"), "{name}");
            let json = fs::read_to_string(&path).unwrap();
            let expected = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{name}: {e}"));
            fixtures.insert(name, expected);
        }
    }
    fixtures
}

fn validate(data: &Data) -> Option<InvoiceData> {
    InvoiceData::from_extracted(&ExtractedInvoice {
        supplier_name: Some(data.supplier_name.clone()),
        supplier_tax_id: Some(data.supplier_tax_id.clone()),
        invoice_number: Some(data.invoice_number.clone()),
        issue_date: Some(data.issue_date.clone()),
        total: Some(data.total.clone()),
        currency: Some(data.currency.clone()),
        bank_account: data.bank_account.clone(),
    })
}

#[test]
fn half_of_the_invoices_are_in_each_language_and_all_are_valid() {
    let mut languages: HashMap<String, usize> = HashMap::new();
    let mut failures = Vec::new();
    for (name, expected) in fixtures() {
        match expected {
            Expected::InReview { language, data, .. } => {
                assert!(validate(&data).is_some(), "{name}");
                *languages.entry(language).or_default() += 1;
            }
            Expected::Failed { failure, .. } => failures.push((name, failure)),
        }
    }
    assert_eq!(
        languages,
        HashMap::from([("es".into(), 6), ("en".into(), 6)])
    );
    assert_eq!(failures, [("not-an-invoice".into(), "unreadable".into())]);
}

/// The demo approves the first five and leaves the other three in review.
#[test]
fn the_demo_invoices_raise_the_expected_flags() {
    let fixtures = fixtures();
    let mut history = SupplierHistory::default();
    let mut names = HashMap::new();
    for number in 1..=8 {
        let name = format!("demo-{number}");
        let Expected::InReview { data, flags, .. } = &fixtures[&name] else {
            panic!("{name} must be an invoice");
        };
        let data = validate(data).unwrap();
        let raised: Vec<_> = check_fraud(&data, &history, FraudLimits::default())
            .into_iter()
            .map(|flag| describe(flag, &names))
            .collect();
        assert_eq!(&raised, flags, "{name}");

        let id = InvoiceId::random();
        let approved = number <= 5;
        names.insert(id, name);
        history.invoices.push(PastInvoice {
            id,
            data,
            status: if approved {
                InvoiceStatus::Approved
            } else {
                InvoiceStatus::InReview
            },
            decided_at: approved.then(|| DateTime::<Utc>::from_timestamp(number, 0).unwrap()),
        });
    }
}

#[test]
fn the_other_invoices_have_no_flags() {
    for (name, expected) in fixtures() {
        if let Expected::InReview { flags, .. } = expected
            && !name.starts_with("demo-")
        {
            assert_eq!(flags, [], "{name}");
        }
    }
}

fn describe(flag: Flag, names: &HashMap<InvoiceId, String>) -> ExpectedFlag {
    match flag {
        Flag::Duplicate {
            matching_invoice,
            reason,
        } => ExpectedFlag::Duplicate {
            matching_file: names[&matching_invoice].clone(),
            reason: match reason {
                DuplicateReason::SameNumber => "same_number".into(),
                DuplicateReason::SameAmountAndDate => "same_amount_and_date".into(),
            },
        },
        Flag::BankAccountChange { previous_account } => ExpectedFlag::BankAccountChange {
            previous_account: previous_account.to_string(),
        },
        Flag::UnusualAmount { median } => ExpectedFlag::UnusualAmount {
            median: format!(
                "{}.{:02}",
                median.minor_units / 100,
                median.minor_units % 100
            ),
        },
    }
}
