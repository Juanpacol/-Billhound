use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    AnalysisInfo, BankAccount, Correction, Currency, Decision, DuplicateReason, FailureReason,
    Flag, FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceNumber, InvoiceStatus, Money,
    Outcome, ReadInfo, SupplierHistory, SupplierTaxId,
};
use chrono::{DateTime, Duration, NaiveDate, Utc};

type Repository<'a> = &'a dyn InvoiceRepository;

/// Checks any repository against the rules of `InvoiceRepository`, and panics
/// on the first one it breaks. It can run on a database that already has data,
/// but nothing else may write to it meanwhile. It leaves its own invoices there.
pub async fn check_repository(repository: Repository<'_>) {
    unknown_invoices_are_not_found(repository).await;
    a_new_invoice_is_saved(repository).await;
    an_analysis_is_saved_once(repository).await;
    the_original_texts_are_kept(repository).await;
    an_old_history_is_a_conflict(repository).await;
    a_correction_replaces_the_data(repository).await;
    a_correction_can_change_the_supplier(repository).await;
    a_decision_is_final(repository).await;
    a_failure_is_final(repository).await;
    history_is_oldest_first(repository).await;
    the_list_is_newest_first(repository).await;
}

async fn unknown_invoices_are_not_found(repository: Repository<'_>) {
    let id = InvoiceId::random();
    let data = data(&new_supplier(), "1");
    let missing = Err(AppError::NotFound);

    assert_eq!(repository.get(id).await, Err(AppError::NotFound));
    assert_eq!(analyse(repository, id, &data, 0).await, missing);
    assert_eq!(correct(repository, id, &data, &data, 0).await, missing);
    assert_eq!(fail(repository, id).await, missing);
    assert_eq!(approve(repository, id, &data).await, missing);
}

async fn a_new_invoice_is_saved(repository: Repository<'_>) {
    let invoice = create(repository, now()).await;
    assert_eq!(repository.get(invoice.id).await.unwrap(), invoice);

    let history = repository.supplier_history(&new_supplier()).await.unwrap();
    assert_eq!(history, SupplierHistory::default(), "a new supplier");
}

async fn an_analysis_is_saved_once(repository: Repository<'_>) {
    let supplier = new_supplier();
    let data = data(&supplier, "1");
    let mut expected = create(repository, now()).await;
    let id = expected.id;

    let flags = [
        Flag::Duplicate {
            matching_invoice: create(repository, now()).await.id,
            reason: DuplicateReason::SameAmountAndDate,
        },
        Flag::BankAccountChange {
            previous_account: BankAccount::new("OLD1").unwrap(),
        },
        Flag::UnusualAmount {
            median: data.total.clone(),
        },
    ];
    let saved = repository
        .save_analysis(id, &data, &flags, &analysis(), 0)
        .await;
    assert_eq!(saved, Ok(()));

    expected.status = InvoiceStatus::InReview;
    expected.data = Some(data.clone());
    expected.flags = flags.to_vec();
    expected.analysis = Some(analysis());
    assert_eq!(repository.get(id).await.unwrap(), expected);

    let history = repository.supplier_history(&supplier).await.unwrap();
    assert_eq!(history.version, 1);
    assert_eq!(history.invoices.len(), 1);
    assert_eq!(history.invoices[0].id, id);
    assert_eq!(history.invoices[0].data, data);
    assert_eq!(history.invoices[0].status, InvoiceStatus::InReview);
    assert_eq!(history.invoices[0].decided_at, None);

    let again = analyse(repository, id, &data, 1).await;
    assert_eq!(again, Err(AppError::WrongStatus), "the same message twice");
    assert_eq!(repository.get(id).await.unwrap(), expected);
}

async fn the_original_texts_are_kept(repository: Repository<'_>) {
    // Equality ignores punctuation and case, so compare the texts themselves.
    fn texts(data: &InvoiceData) -> [&str; 3] {
        [
            data.supplier_tax_id.original(),
            data.invoice_number.original(),
            data.bank_account.as_ref().unwrap().original(),
        ]
    }

    let clean = new_supplier();
    let supplier = SupplierTaxId::new(&format!("x-{clean}")).unwrap();
    let mut before = data(&supplier, "f-1/a");
    before.bank_account = BankAccount::new("es00 12-34");
    let mut after = before.clone();
    after.invoice_number = InvoiceNumber::new("F 1.A").unwrap();

    let id = in_review(repository, &before, 0).await;
    let saved = repository.get(id).await.unwrap().data.unwrap();
    assert_eq!(texts(&saved), texts(&before));

    assert_eq!(correct(repository, id, &before, &after, 1).await, Ok(()));
    let invoice = repository.get(id).await.unwrap();
    assert_eq!(texts(&invoice.data.unwrap()), texts(&after));
    assert_eq!(texts(&invoice.corrections[0].before), texts(&before));
    assert_eq!(texts(&invoice.corrections[0].after), texts(&after));

    // The same supplier written in another way has the same history.
    let same = SupplierTaxId::new(supplier.clean()).unwrap();
    let history = repository.supplier_history(&same).await.unwrap();
    assert_eq!(texts(&history.invoices[0].data), texts(&after));
}

async fn an_old_history_is_a_conflict(repository: Repository<'_>) {
    let supplier = new_supplier();
    in_review(repository, &data(&supplier, "1"), 0).await;
    let second = create(repository, now()).await;

    let data = data(&supplier, "2");
    let old = analyse(repository, second.id, &data, 0).await;
    assert_eq!(old, Err(AppError::Conflict));
    assert_eq!(repository.get(second.id).await.unwrap(), second);
    assert_eq!(version(repository, &supplier).await, 1, "nothing was saved");

    assert_eq!(analyse(repository, second.id, &data, 1).await, Ok(()));
    assert_eq!(version(repository, &supplier).await, 2);
}

async fn a_correction_replaces_the_data(repository: Repository<'_>) {
    let supplier = new_supplier();
    let before = data(&supplier, "1");
    let mut after = data(&supplier, "2");
    after.bank_account = None;

    let waiting = create(repository, now()).await.id;
    let too_early = correct(repository, waiting, &before, &after, 0).await;
    assert_eq!(too_early, Err(AppError::WrongStatus));

    let id = in_review(repository, &before, 0).await;
    let saved = repository.get(id).await.unwrap();
    let old_version = correct(repository, id, &before, &after, 0).await;
    assert_eq!(old_version, Err(AppError::Conflict));
    let old_data = correct(repository, id, &after, &before, 1).await;
    assert_eq!(old_data, Err(AppError::Conflict), "someone changed it");
    assert_eq!(repository.get(id).await.unwrap(), saved);

    let correction = correction(&before, &after);
    let flags = [Flag::UnusualAmount {
        median: after.total.clone(),
    }];
    let limits = FraudLimits {
        times_median: 4,
        min_approved_invoices: 6,
    };
    let result = repository
        .save_correction(id, &correction, &flags, limits, 1)
        .await;
    assert_eq!(result, Ok(()));

    let mut expected = saved;
    expected.data = Some(after.clone());
    expected.flags = flags.to_vec();
    expected.analysis.as_mut().unwrap().limits = limits;
    expected.corrections = vec![correction];
    assert_eq!(repository.get(id).await.unwrap(), expected);
    assert_eq!(version(repository, &supplier).await, 2);

    assert_eq!(correct(repository, id, &after, &before, 2).await, Ok(()));
    let corrections = repository.get(id).await.unwrap().corrections;
    assert_eq!(corrections.len(), 2);
    assert_eq!(corrections[0].before, before, "the oldest comes first");
}

async fn a_correction_can_change_the_supplier(repository: Repository<'_>) {
    let (old, new) = (new_supplier(), new_supplier());
    let (before, after) = (data(&old, "1"), data(&new, "1"));
    let id = in_review(repository, &before, 0).await;

    assert_eq!(correct(repository, id, &before, &after, 0).await, Ok(()));

    let old_history = repository.supplier_history(&old).await.unwrap();
    assert_eq!(old_history.version, 2);
    assert!(old_history.invoices.is_empty());
    let new_history = repository.supplier_history(&new).await.unwrap();
    assert_eq!(new_history.version, 1);
    assert_eq!(new_history.invoices[0].id, id);
}

async fn a_decision_is_final(repository: Repository<'_>) {
    let waiting = create(repository, now()).await.id;
    let too_early = approve(repository, waiting, &data(&new_supplier(), "1")).await;
    assert_eq!(too_early, Err(AppError::WrongStatus));

    for (outcome, status) in [
        (Outcome::Approved, InvoiceStatus::Approved),
        (Outcome::Rejected, InvoiceStatus::Rejected),
    ] {
        let supplier = new_supplier();
        let data = data(&supplier, "1");
        let id = in_review(repository, &data, 0).await;
        let mut expected = repository.get(id).await.unwrap();

        let mut old_data = data.clone();
        old_data.total.minor_units += 1;
        let outdated = approve(repository, id, &old_data).await;
        assert_eq!(outdated, Err(AppError::Conflict), "someone changed it");
        assert_eq!(repository.get(id).await.unwrap(), expected);

        let decision = decision(outcome);
        let saved = repository.save_decision(id, &data, &decision).await;
        assert_eq!(saved, Ok(()));
        expected.status = status;
        expected.decision = Some(decision.clone());
        assert_eq!(repository.get(id).await.unwrap(), expected);

        let history = repository.supplier_history(&supplier).await.unwrap();
        assert_eq!(history.version, 1, "a decision keeps the version");
        assert_eq!(history.invoices[0].status, status);
        assert_eq!(history.invoices[0].decided_at, Some(decision.decided_at));

        let wrong = Err(AppError::WrongStatus);
        assert_eq!(approve(repository, id, &data).await, wrong);
        assert_eq!(correct(repository, id, &data, &data, 1).await, wrong);
        assert_eq!(repository.get(id).await.unwrap(), expected);
    }
}

async fn a_failure_is_final(repository: Repository<'_>) {
    for reason in [FailureReason::Unreadable, FailureReason::InvalidData] {
        let mut expected = create(repository, now()).await;
        let id = expected.id;
        assert_eq!(repository.mark_failed(id, reason).await, Ok(()));

        expected.status = InvoiceStatus::Failed;
        expected.failure = Some(reason);
        assert_eq!(repository.get(id).await.unwrap(), expected);

        let wrong = Err(AppError::WrongStatus);
        let data = data(&new_supplier(), "1");
        assert_eq!(fail(repository, id).await, wrong);
        assert_eq!(analyse(repository, id, &data, 0).await, wrong);
        assert_eq!(approve(repository, id, &data).await, wrong);
    }

    let reviewed = in_review(repository, &data(&new_supplier(), "1"), 0).await;
    assert_eq!(fail(repository, reviewed).await, Err(AppError::WrongStatus));
}

async fn history_is_oldest_first(repository: Repository<'_>) {
    let supplier = new_supplier();
    let newer = create(repository, now()).await.id;
    let older = create(repository, now() - Duration::days(1)).await.id;
    analyse(repository, newer, &data(&supplier, "1"), 0)
        .await
        .unwrap();
    analyse(repository, older, &data(&supplier, "2"), 1)
        .await
        .unwrap();

    let history = repository.supplier_history(&supplier).await.unwrap();
    let ids: Vec<_> = history.invoices.iter().map(|past| past.id).collect();
    assert_eq!(ids, [older, newer]);
}

async fn the_list_is_newest_first(repository: Repository<'_>) {
    // Later than every other invoice, so these are the ones listed.
    let newest = repository.list(None).await.unwrap()[0].created_at;
    let start = newest + Duration::seconds(1);
    let mut newest_first = Vec::new();
    for second in 0..101 {
        let invoice = create(repository, start + Duration::seconds(second)).await;
        newest_first.insert(0, invoice.id);
    }
    newest_first.truncate(100);

    for status in [None, Some(InvoiceStatus::Pending)] {
        let invoices = repository.list(status).await.unwrap();
        let ids: Vec<_> = invoices.iter().map(|invoice| invoice.id).collect();
        assert_eq!(ids, newest_first, "{status:?}");
    }

    let newest = newest_first[0];
    assert_eq!(fail(repository, newest).await, Ok(()));
    let failed = repository.list(Some(InvoiceStatus::Failed)).await.unwrap();
    assert_eq!(failed[0].id, newest);
    assert!(failed.iter().all(|i| i.status == InvoiceStatus::Failed));
}

async fn create(repository: Repository<'_>, created_at: DateTime<Utc>) -> Invoice {
    let invoice = Invoice::pending(InvoiceId::random(), "check.pdf".into(), created_at);
    assert_eq!(repository.create(&invoice).await, Ok(()));
    invoice
}

async fn in_review(repository: Repository<'_>, data: &InvoiceData, version: i64) -> InvoiceId {
    let id = create(repository, now()).await.id;
    assert_eq!(analyse(repository, id, data, version).await, Ok(()));
    id
}

async fn analyse(
    repository: Repository<'_>,
    id: InvoiceId,
    data: &InvoiceData,
    version: i64,
) -> Result<(), AppError> {
    repository
        .save_analysis(id, data, &[], &analysis(), version)
        .await
}

async fn correct(
    repository: Repository<'_>,
    id: InvoiceId,
    before: &InvoiceData,
    after: &InvoiceData,
    version: i64,
) -> Result<(), AppError> {
    let correction = correction(before, after);
    repository
        .save_correction(id, &correction, &[], analysis().limits, version)
        .await
}

async fn fail(repository: Repository<'_>, id: InvoiceId) -> Result<(), AppError> {
    repository.mark_failed(id, FailureReason::Unreadable).await
}

async fn approve(
    repository: Repository<'_>,
    id: InvoiceId,
    seen: &InvoiceData,
) -> Result<(), AppError> {
    repository
        .save_decision(id, seen, &decision(Outcome::Approved))
        .await
}

async fn version(repository: Repository<'_>, supplier: &SupplierTaxId) -> i64 {
    repository.supplier_history(supplier).await.unwrap().version
}

/// A supplier that no other check uses.
fn new_supplier() -> SupplierTaxId {
    SupplierTaxId::new(&InvoiceId::random().to_string()).unwrap()
}

/// Databases keep microseconds, so the check does not use anything smaller.
fn now() -> DateTime<Utc> {
    DateTime::from_timestamp_micros(Utc::now().timestamp_micros()).unwrap()
}

fn data(supplier: &SupplierTaxId, number: &str) -> InvoiceData {
    InvoiceData {
        supplier_name: "Compañía de Prueba".into(),
        supplier_tax_id: supplier.clone(),
        invoice_number: InvoiceNumber::new(number).unwrap(),
        issue_date: NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(),
        total: Money {
            minor_units: 123_456,
            currency: Currency::new("EUR").unwrap(),
        },
        bank_account: BankAccount::new("ES001234"),
    }
}

fn analysis() -> AnalysisInfo {
    AnalysisInfo {
        read: ReadInfo {
            model: "check".into(),
            prompt_version: "1".into(),
            input_tokens: 10,
            output_tokens: 20,
        },
        limits: FraudLimits::default(),
    }
}

fn correction(before: &InvoiceData, after: &InvoiceData) -> Correction {
    Correction {
        before: before.clone(),
        after: after.clone(),
        analyst: "check-analyst".into(),
        corrected_at: now(),
    }
}

fn decision(outcome: Outcome) -> Decision {
    Decision {
        outcome,
        analyst: "check-analyst".into(),
        note: Some("Checked by phone".into()),
        decided_at: now(),
    }
}
