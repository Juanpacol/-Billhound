//! These tests write rows in a real cluster, so they are ignored by default.
//! Set DSQL_TEST_ENDPOINT to the address of a throwaway one.

use std::{env, sync::Arc};

use billhound_application::{AppError, ports::InvoiceRepository, process_invoice::ProcessInvoice};
use billhound_domain::{
    AnalysisInfo, Correction, Decision, DuplicateReason, ExtractedInvoice, Flag, FraudLimits,
    Invoice, InvoiceData, InvoiceId, InvoiceStatus, Outcome, ReadInfo, SupplierTaxId,
};
use billhound_dsql::{DsqlRepository, migrate};
use billhound_fakes::{FakeReader, FakeStorage, check_repository};
use chrono::{DateTime, SubsecRound, Utc};
use tokio::sync::OnceCell;

fn endpoint() -> String {
    env::var("DSQL_TEST_ENDPOINT").expect("set DSQL_TEST_ENDPOINT to a throwaway cluster")
}

/// Updates the tables only once. DSQL can reject a save soon after that.
async fn repository() -> DsqlRepository {
    static TABLES: OnceCell<()> = OnceCell::const_new();
    TABLES
        .get_or_init(async || migrate(&endpoint()).await.unwrap())
        .await;
    DsqlRepository::connect(&endpoint()).await.unwrap()
}

/// The database keeps microseconds.
fn now() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(6)
}

async fn create(repository: &DsqlRepository, name: &str, created_at: DateTime<Utc>) -> Invoice {
    let invoice = Invoice::pending(InvoiceId::random(), name.into(), created_at);
    repository.create(&invoice).await.unwrap();
    invoice
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn follows_the_repository_rules() {
    let repository = repository().await;
    check_repository(&repository).await;
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn text_is_never_sql() {
    let repository = repository().await;
    let name = "Factura ñ'); DROP TABLE flags; --.pdf";
    let invoice = create(&repository, name, now()).await;
    assert_eq!(repository.get(invoice.id).await, Ok(invoice));
}

/// An invoice of a supplier that no other test uses.
fn extracted() -> ExtractedInvoice {
    ExtractedInvoice {
        supplier_name: Some("Papelería Ejemplo".into()),
        supplier_tax_id: Some(format!("x-{}", InvoiceId::random())),
        invoice_number: Some("F-101".into()),
        issue_date: Some("2026-01-31".into()),
        total: Some("1234.56".into()),
        currency: Some("EUR".into()),
        bank_account: Some("ES 11".into()),
    }
}

fn data() -> InvoiceData {
    InvoiceData::from_extracted(&extracted()).unwrap()
}

fn analysis() -> AnalysisInfo {
    AnalysisInfo {
        read: ReadInfo {
            model: "test".into(),
            prompt_version: "1".into(),
            input_tokens: 10,
            output_tokens: 20,
        },
        limits: FraudLimits::default(),
    }
}

async fn save(
    repository: &DsqlRepository,
    id: InvoiceId,
    data: &InvoiceData,
    version: i64,
) -> Result<(), AppError> {
    repository
        .save_analysis(id, data, &[], &analysis(), version)
        .await
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_save_that_fails_changes_nothing() {
    let repository = repository().await;
    let data = data();
    let first = create(&repository, "a.pdf", now()).await.id;
    save(&repository, first, &data, 0).await.unwrap();

    let second = create(&repository, "b.pdf", now()).await;
    for old_version in [0, 5] {
        let result = save(&repository, second.id, &data, old_version).await;
        assert_eq!(result, Err(AppError::Conflict), "version {old_version}");
    }

    // This one fails at the last step, after the other changes.
    let flags = [Flag::Duplicate {
        matching_invoice: InvoiceId::random(),
        reason: DuplicateReason::SameNumber,
    }];
    let result = repository
        .save_analysis(second.id, &data, &flags, &analysis(), 1)
        .await;
    assert!(matches!(result, Err(AppError::Unavailable(_))));

    assert_eq!(repository.get(second.id).await, Ok(second));
    let history = repository.supplier_history(&data.supplier_tax_id).await;
    assert_eq!(history.unwrap().version, 1);
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn only_one_of_two_saves_at_the_same_time_wins() {
    let repository = repository().await;
    let data = data();
    // The first round has a new supplier, and the others an existing one.
    for version in 0..4 {
        let a = create(&repository, "a.pdf", now()).await.id;
        let b = create(&repository, "b.pdf", now()).await.id;
        let results = tokio::join!(
            save(&repository, a, &data, version),
            save(&repository, b, &data, version),
        );
        let (winner, loser) = match results {
            (Ok(()), Err(AppError::Conflict)) => (a, b),
            (Err(AppError::Conflict), Ok(())) => (b, a),
            other => panic!("one must win: {other:?}"),
        };
        let status = async |id| repository.get(id).await.unwrap().status;
        assert_eq!(status(winner).await, InvoiceStatus::InReview);
        assert_eq!(status(loser).await, InvoiceStatus::Pending);
    }
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn two_equal_invoices_at_the_same_time_give_one_duplicate() {
    let repository = Arc::new(repository().await);
    let storage = Arc::new(FakeStorage::default());
    let process = ProcessInvoice {
        repository: repository.clone(),
        storage: storage.clone(),
        reader: Arc::new(FakeReader::new(Ok(extracted()))),
    };
    let a = create(&repository, "a.pdf", now()).await.id;
    let b = create(&repository, "b.pdf", now()).await.id;
    storage.put(a, Vec::new());
    storage.put(b, Vec::new());

    // Each invoice also arrives twice.
    let results = tokio::join!(
        process.run(a),
        process.run(b),
        process.run(a),
        process.run(b)
    );
    assert_eq!(results, (Ok(()), Ok(()), Ok(()), Ok(())));

    let mut flags = repository.get(a).await.unwrap().flags;
    flags.extend(repository.get(b).await.unwrap().flags);
    assert!(matches!(flags[..], [Flag::Duplicate { .. }]), "{flags:?}");
}

/// An invoice in review, which is the first one of its supplier.
async fn in_review(repository: &DsqlRepository, data: &InvoiceData) -> Invoice {
    let id = create(repository, "a.pdf", now()).await.id;
    let flags = [Flag::UnusualAmount {
        median: data.total.clone(),
    }];
    repository
        .save_analysis(id, data, &flags, &analysis(), 0)
        .await
        .unwrap();
    repository.get(id).await.unwrap()
}

fn correction(before: &InvoiceData, after: &InvoiceData) -> Correction {
    Correction {
        before: before.clone(),
        after: after.clone(),
        analyst: "ana".into(),
        corrected_at: now(),
    }
}

async fn correct(
    repository: &DsqlRepository,
    id: InvoiceId,
    correction: &Correction,
    version: i64,
) -> Result<(), AppError> {
    repository
        .save_correction(id, correction, &[], FraudLimits::default(), version)
        .await
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn only_one_of_two_corrections_at_the_same_time_wins() {
    let repository = repository().await;
    let first = data();
    let id = in_review(&repository, &first).await.id;
    let mut second = first.clone();
    second.total.minor_units = 5;
    // Another supplier, so the two corrections raise different versions.
    let mut third = first.clone();
    third.supplier_tax_id = SupplierTaxId::new(&format!("z-{}", InvoiceId::random())).unwrap();

    let changes = [correction(&first, &second), correction(&first, &third)];
    let results = tokio::join!(
        correct(&repository, id, &changes[0], 1),
        correct(&repository, id, &changes[1], 0),
    );
    let winner = match results {
        (Ok(()), Err(AppError::Conflict)) => second,
        (Err(AppError::Conflict), Ok(())) => third,
        other => panic!("one must win: {other:?}"),
    };
    let invoice = repository.get(id).await.unwrap();
    assert_eq!(invoice.data, Some(winner));
    assert_eq!(invoice.corrections.len(), 1);
}

async fn decide(
    repository: &DsqlRepository,
    id: InvoiceId,
    seen: &InvoiceData,
    outcome: Outcome,
) -> Result<(), AppError> {
    let decision = Decision {
        outcome,
        analyst: "ana".into(),
        note: None,
        decided_at: now(),
    };
    repository.save_decision(id, seen, &decision).await
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn only_one_of_two_decisions_at_the_same_time_wins() {
    let repository = repository().await;
    let data = data();
    let id = in_review(&repository, &data).await.id;
    let results = tokio::join!(
        decide(&repository, id, &data, Outcome::Approved),
        decide(&repository, id, &data, Outcome::Rejected),
    );
    let winner = match results {
        (Ok(()), Err(AppError::WrongStatus)) => (InvoiceStatus::Approved, Outcome::Approved),
        (Err(AppError::WrongStatus), Ok(())) => (InvoiceStatus::Rejected, Outcome::Rejected),
        other => panic!("one must win: {other:?}"),
    };
    let invoice = repository.get(id).await.unwrap();
    assert_eq!((invoice.status, invoice.decision.unwrap().outcome), winner);
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_decision_and_a_correction_at_the_same_time_never_both_win() {
    let repository = repository().await;
    let first = data();
    let id = in_review(&repository, &first).await.id;
    let mut second = first.clone();
    second.total.minor_units = 5;

    let change = correction(&first, &second);
    let results = tokio::join!(
        decide(&repository, id, &first, Outcome::Approved),
        correct(&repository, id, &change, 1),
    );
    let winner = match results {
        (Ok(()), Err(AppError::WrongStatus | AppError::Conflict)) => {
            (InvoiceStatus::Approved, first)
        }
        (Err(AppError::Conflict), Ok(())) => (InvoiceStatus::InReview, second),
        other => panic!("one must win: {other:?}"),
    };
    let invoice = repository.get(id).await.unwrap();
    assert_eq!((invoice.status, invoice.data.unwrap()), winner);
}
