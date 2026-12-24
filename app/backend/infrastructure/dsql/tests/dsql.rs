//! These tests write rows in a real cluster, so they are ignored by default.
//! Set DSQL_TEST_ENDPOINT to the address of a throwaway one.

use std::env;

use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    DuplicateReason, FailureReason, Flag, Invoice, InvoiceId, InvoiceStatus, Outcome,
};
use billhound_dsql::{DsqlRepository, migrate};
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
