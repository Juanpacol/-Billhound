//! These tests write rows in a real cluster, so they are ignored by default.
//! Set DSQL_TEST_ENDPOINT to the address of a throwaway one.

use std::{env, sync::Arc};

use billhound_application::{AppError, ports::InvoiceRepository, process_invoice::ProcessInvoice};
use billhound_domain::{
    AnalysisInfo, BankAccount, Correction, DuplicateReason, ExtractedInvoice, FailureReason, Flag,
    FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceStatus, Outcome, ReadInfo,
    SupplierHistory, SupplierTaxId,
};
use billhound_dsql::{DsqlRepository, migrate};
use billhound_fakes::{FakeReader, FakeStorage};
use chrono::{DateTime, Duration, SubsecRound, Utc};
use sqlx::AssertSqlSafe;

fn endpoint() -> String {
    env::var("DSQL_TEST_ENDPOINT").expect("set DSQL_TEST_ENDPOINT to a throwaway cluster")
}

async fn repository() -> DsqlRepository {
    migrate(&endpoint()).await.unwrap();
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

/// Runs SQL that later steps of the repository will run by themselves.
async fn run_sql(sql: String) {
    let url = format!("postgres://admin@{}/postgres", endpoint());
    let mut connection = aurora_dsql_sqlx_connector::connection::connect(&url)
        .await
        .unwrap();
    sqlx::query(AssertSqlSafe(sql))
        .execute(&mut connection)
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn invoices_are_saved_and_listed() {
    let repository = repository().await;

    let missing = repository.get(InvoiceId::random()).await;
    assert_eq!(missing, Err(AppError::NotFound));

    // The name is data and never SQL. The dates are later than other tests.
    let start = now() + Duration::days(1);
    let name = "Factura ñ'); DROP TABLE flags; --.pdf";
    let old = create(&repository, name, start).await;
    let new = create(&repository, "new.pdf", start + Duration::seconds(1)).await;
    assert_eq!(repository.get(old.id).await, Ok(old.clone()));

    for status in [None, Some(InvoiceStatus::Pending)] {
        let invoices = repository.list(status).await.unwrap();
        assert_eq!(invoices[..2], [new.clone(), old.clone()], "{status:?}");
    }
    let approved = repository.list(Some(InvoiceStatus::Approved)).await;
    assert!(approved.unwrap().iter().all(|i| i.id != old.id));
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn every_detail_of_an_invoice_is_read() {
    let repository = repository().await;
    let other = create(&repository, "other.pdf", now()).await.id;
    let id = create(&repository, "full.pdf", now()).await.id;
    for sql in [
        "INSERT INTO suppliers VALUES ('B1', 1) ON CONFLICT DO NOTHING".to_owned(),
        format!(
            "UPDATE invoices SET status = 'approved', supplier_id = 'B1',
                supplier_name = 'Papelería', supplier_tax_id = 'b-1', invoice_number = 'F-1',
                issue_date = '2026-01-31', total_minor_units = {}, currency = 'EUR',
                bank_account = 'ES 1', model = 'm', prompt_version = '1', input_tokens = 7,
                output_tokens = 8, times_median = 3, min_approved_invoices = 5
            WHERE id = '{id}'",
            i64::MAX
        ),
        format!(
            "INSERT INTO flags (invoice_id, position, kind, matching_invoice_id,
                duplicate_reason, previous_account, median_minor_units, median_currency)
            VALUES ('{id}', 1, 'bank_account_change', NULL, NULL, 'ES 0', NULL, NULL),
                ('{id}', 2, 'unusual_amount', NULL, NULL, NULL, 5, 'EUR'),
                ('{id}', 0, 'duplicate', '{other}', 'same_number', NULL, NULL, NULL)"
        ),
        format!(
            "INSERT INTO corrections VALUES
                ('{id}', 1, 'eva', now(), 'P', 'b-1', 'F-0', '2026-01-31', 2, 'EUR', 'ES 1',
                    'P', 'b-1', 'F-1', '2026-01-31', 3, 'EUR', 'ES 1'),
                ('{id}', 0, 'ana', now(), 'P', 'b-1', 'F-9', '2026-01-31', 1, 'EUR', NULL,
                    'P', 'b-1', 'F-0', '2026-01-31', 2, 'EUR', 'ES 1')"
        ),
        format!("INSERT INTO decisions VALUES ('{id}', 'approved', 'ana', 'ok', now())"),
    ] {
        run_sql(sql).await;
    }

    let invoice = repository.get(id).await.unwrap();
    assert_eq!(invoice.status, InvoiceStatus::Approved);
    let data = invoice.data.unwrap();
    assert_eq!(data.supplier_tax_id.original(), "b-1");
    assert_eq!(data.issue_date.to_string(), "2026-01-31");
    assert_eq!(data.total.minor_units, i64::MAX);
    assert_eq!(data.bank_account.unwrap().original(), "ES 1");
    let analysis = invoice.analysis.unwrap();
    assert_eq!(
        (analysis.read.input_tokens, analysis.read.output_tokens),
        (7, 8)
    );
    assert_eq!(analysis.limits.min_approved_invoices, 5);

    let expected = Flag::Duplicate {
        matching_invoice: other,
        reason: DuplicateReason::SameNumber,
    };
    assert_eq!(invoice.flags[0], expected);
    assert!(matches!(invoice.flags[1], Flag::BankAccountChange { .. }));
    assert!(matches!(&invoice.flags[2], Flag::UnusualAmount { median } if median.minor_units == 5));

    let corrections = invoice.corrections;
    let analysts: Vec<_> = corrections.iter().map(|c| c.analyst.as_str()).collect();
    assert_eq!(analysts, ["ana", "eva"]);
    assert_eq!(corrections[0].before.bank_account, None);
    assert_eq!(corrections[0].after, corrections[1].before);

    let decision = invoice.decision.unwrap();
    assert_eq!(decision.outcome, Outcome::Approved);
    assert_eq!(
        (decision.analyst.as_str(), decision.note.as_deref()),
        ("ana", Some("ok"))
    );

    let listed = repository
        .list(Some(InvoiceStatus::Approved))
        .await
        .unwrap();
    let listed = listed.iter().find(|invoice| invoice.id == id).unwrap();
    assert_eq!((listed.flags.len(), listed.corrections.len()), (3, 2));
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_failed_invoice_shows_its_reason() {
    let repository = repository().await;
    let id = create(&repository, "bad.pdf", now()).await.id;
    run_sql(format!(
        "UPDATE invoices SET status = 'failed', failure = 'invalid_data' WHERE id = '{id}'"
    ))
    .await;
    let invoice = repository.get(id).await.unwrap();
    assert_eq!(invoice.status, InvoiceStatus::Failed);
    assert_eq!(invoice.failure, Some(FailureReason::InvalidData));
    assert_eq!(invoice.data, None);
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
async fn an_analysis_is_saved_with_its_flags() {
    let repository = repository().await;
    let data = data();
    let empty = repository.supplier_history(&data.supplier_tax_id).await;
    assert_eq!(empty, Ok(SupplierHistory::default()));

    let mut expected = create(&repository, "a.pdf", now()).await;
    let id = expected.id;
    expected.status = InvoiceStatus::InReview;
    expected.data = Some(data.clone());
    expected.analysis = Some(analysis());
    expected.flags = vec![
        Flag::Duplicate {
            matching_invoice: create(&repository, "b.pdf", now()).await.id,
            reason: DuplicateReason::SameAmountAndDate,
        },
        Flag::BankAccountChange {
            previous_account: BankAccount::new("ES 00").unwrap(),
        },
        Flag::UnusualAmount {
            median: data.total.clone(),
        },
    ];
    let saved = repository
        .save_analysis(id, &data, &expected.flags, &analysis(), 0)
        .await;
    assert_eq!(saved, Ok(()));
    assert_eq!(repository.get(id).await, Ok(expected));

    let history = repository.supplier_history(&data.supplier_tax_id).await;
    let history = history.unwrap();
    assert_eq!(history.version, 1);
    assert_eq!((history.invoices.len(), history.invoices[0].id), (1, id));
    assert_eq!(history.invoices[0].data, data);

    let again = save(&repository, id, &data, 1).await;
    assert_eq!(again, Err(AppError::WrongStatus));
    let missing = save(&repository, InvoiceId::random(), &data, 1).await;
    assert_eq!(missing, Err(AppError::NotFound));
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

async fn version(repository: &DsqlRepository, data: &InvoiceData) -> i64 {
    let history = repository.supplier_history(&data.supplier_tax_id).await;
    history.unwrap().version
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_correction_replaces_the_data_and_keeps_the_old_one() {
    let repository = repository().await;
    let first = data();
    let mut expected = in_review(&repository, &first).await;

    let mut second = first.clone();
    second.total.minor_units = 5;
    second.bank_account = None;
    let limits = FraudLimits {
        times_median: 4,
        min_approved_invoices: 6,
    };
    let flags = vec![Flag::BankAccountChange {
        previous_account: BankAccount::new("ES 00").unwrap(),
    }];
    let change = correction(&first, &second);
    let saved = repository
        .save_correction(expected.id, &change, &flags, limits, 1)
        .await;
    assert_eq!(saved, Ok(()));

    let back = correction(&second, &first);
    expected.corrections = vec![change];
    expected.data = Some(second);
    expected.flags = flags;
    expected.analysis.as_mut().unwrap().limits = limits;
    assert_eq!(repository.get(expected.id).await, Ok(expected.clone()));

    assert_eq!(correct(&repository, expected.id, &back, 2).await, Ok(()));
    expected.corrections.push(back);
    let invoice = repository.get(expected.id).await.unwrap();
    assert_eq!(invoice.corrections, expected.corrections);
    assert_eq!(invoice.data, Some(first.clone()));
    assert_eq!(invoice.flags, []);
    assert_eq!(version(&repository, &first).await, 3);
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_correction_can_move_an_invoice_to_another_supplier() {
    let repository = repository().await;
    let old = data();
    let invoice = in_review(&repository, &old).await;
    let mut new = old.clone();
    new.supplier_tax_id = SupplierTaxId::new(&format!("y-{}", InvoiceId::random())).unwrap();

    let change = correction(&old, &new);
    assert_eq!(correct(&repository, invoice.id, &change, 0).await, Ok(()));

    let history = repository.supplier_history(&old.supplier_tax_id).await;
    let history = history.unwrap();
    assert_eq!((history.version, history.invoices.len()), (2, 0));
    let history = repository.supplier_history(&new.supplier_tax_id).await;
    let history = history.unwrap();
    assert_eq!((history.version, history.invoices[0].id), (1, invoice.id));
}

#[tokio::test]
#[ignore = "needs a DSQL cluster"]
async fn a_correction_that_fails_changes_nothing() {
    let repository = repository().await;
    let first = data();
    let invoice = in_review(&repository, &first).await;
    let mut second = first.clone();
    second.total.minor_units = 5;

    let change = correction(&first, &second);
    for old_version in [0, 5] {
        let result = correct(&repository, invoice.id, &change, old_version).await;
        assert_eq!(result, Err(AppError::Conflict), "version {old_version}");
    }
    let old_view = correction(&second, &first);
    let result = correct(&repository, invoice.id, &old_view, 1).await;
    assert_eq!(result, Err(AppError::Conflict));

    let pending = create(&repository, "b.pdf", now()).await.id;
    let result = correct(&repository, pending, &change, 1).await;
    assert_eq!(result, Err(AppError::WrongStatus));
    let result = correct(&repository, InvoiceId::random(), &change, 1).await;
    assert_eq!(result, Err(AppError::NotFound));

    assert_eq!(repository.get(invoice.id).await, Ok(invoice));
    assert_eq!(version(&repository, &first).await, 1);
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
