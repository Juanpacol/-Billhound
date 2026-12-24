mod common;

use std::sync::Arc;

use billhound_application::{AppError, correct_invoice::CorrectInvoice, ports::InvoiceRepository};
use billhound_domain::{
    ExtractedInvoice, Flag, Invoice, InvoiceData, InvoiceId, InvoiceNumber, InvoiceStatus,
};
use chrono::Utc;
use common::{BusyRepository, duplicate_of, extracted};

fn data(number: &str) -> InvoiceData {
    InvoiceData::from_extracted(&ExtractedInvoice {
        invoice_number: Some(number.into()),
        // Each number has its own total, so only the number can match.
        total: Some(format!("{}.00", number.len() * 100 + 1)),
        ..extracted()
    })
    .unwrap()
}

async fn pending(repository: &BusyRepository) -> InvoiceId {
    let id = InvoiceId::random();
    let invoice = Invoice::pending(id, "invoice.pdf".into(), Utc::now());
    repository.create(&invoice).await.unwrap();
    id
}

/// An invoice in review with the data of the rivals, F-101.
async fn in_review(repository: &BusyRepository) -> (InvoiceId, InvoiceData) {
    let id = pending(repository).await;
    repository.rivals.lock().unwrap().push(id);
    repository.let_a_rival_save().await;
    let data = repository.get(id).await.unwrap().data.unwrap();
    (id, data)
}

async fn correct(
    repository: &Arc<BusyRepository>,
    id: InvoiceId,
    seen: &InvoiceData,
    after: &InvoiceData,
) -> Result<(), AppError> {
    let use_case = CorrectInvoice {
        repository: repository.clone(),
    };
    use_case.run(id, seen, after, "ana").await
}

async fn flags(repository: &BusyRepository, id: InvoiceId) -> Vec<Flag> {
    repository.get(id).await.unwrap().flags
}

#[tokio::test]
async fn an_invoice_is_never_a_duplicate_of_itself() {
    let repository = Arc::new(BusyRepository::default());
    let (id, seen) = in_review(&repository).await;
    let mut after = seen.clone();
    after.supplier_name = "Another name".into();
    assert_eq!(correct(&repository, id, &seen, &after).await, Ok(()));
    assert_eq!(flags(&repository, id).await, []);
}

#[tokio::test]
async fn the_earlier_values_are_kept_as_they_were_written() {
    let repository = Arc::new(BusyRepository::default());
    let (id, saved) = in_review(&repository).await;
    let mut seen = saved.clone();
    seen.invoice_number = InvoiceNumber::new("f101").unwrap();
    correct(&repository, id, &seen, &data("F-2")).await.unwrap();

    let correction = repository.get(id).await.unwrap().corrections.remove(0);
    assert_eq!(correction.before.invoice_number.original(), "F-101");
    assert_eq!(correction.after.invoice_number.original(), "F-2");
    assert_eq!(correction.analyst, "ana");
}

#[tokio::test]
async fn an_old_view_of_the_invoice_is_a_conflict() {
    let repository = Arc::new(BusyRepository::default());
    let (id, seen) = in_review(&repository).await;
    let first = data("F-2");
    correct(&repository, id, &seen, &first).await.unwrap();

    let second = correct(&repository, id, &seen, &data("F-33")).await;
    assert_eq!(second, Err(AppError::Conflict));
    let invoice = repository.get(id).await.unwrap();
    assert_eq!(invoice.data, Some(first));
    assert_eq!(invoice.corrections.len(), 1);
}

#[tokio::test]
async fn an_invoice_that_arrives_at_the_same_time_is_checked() {
    let repository = Arc::new(BusyRepository::default());
    let (id, seen) = in_review(&repository).await;
    // The rival has the number F-101 too, and is saved in the middle.
    let rival = pending(&repository).await;
    repository.rivals.lock().unwrap().push(rival);

    let mut after = seen.clone();
    after.supplier_name = "Another name".into();
    assert_eq!(correct(&repository, id, &seen, &after).await, Ok(()));
    assert_eq!(flags(&repository, id).await, [duplicate_of(rival)]);
}

#[tokio::test]
async fn the_check_repeats_three_times_at_most() {
    for (rivals, expected) in [(3, Ok(())), (4, Err(AppError::Conflict))] {
        let repository = Arc::new(BusyRepository::default());
        let (id, seen) = in_review(&repository).await;
        for _ in 0..rivals {
            let rival = pending(&repository).await;
            repository.rivals.lock().unwrap().push(rival);
        }
        let result = correct(&repository, id, &seen, &data("F-2")).await;
        assert_eq!(result, expected, "{rivals} rivals");
    }
}

#[tokio::test]
async fn a_pending_invoice_cannot_be_corrected() {
    let repository = Arc::new(BusyRepository::default());
    let id = pending(&repository).await;
    let result = correct(&repository, id, &data("F-2"), &data("F-33")).await;
    assert_eq!(result, Err(AppError::WrongStatus));
    let status = repository.get(id).await.unwrap().status;
    assert_eq!(status, InvoiceStatus::Pending);
}
