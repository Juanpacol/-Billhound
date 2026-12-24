mod common;

use billhound_application::AppError;
use billhound_domain::{InvoiceId, InvoiceStatus};
use billhound_worker::handle;
use common::{Setup, extracted, files_arrived, key, sqs_event};
use serde_json::json;

#[tokio::test]
async fn one_event_can_have_several_files() {
    let setup = Setup::new(Ok(extracted()));
    let ids = [setup.upload().await, setup.upload().await];
    let event = files_arrived(&ids.map(key));
    handle(event, &setup.process).await.unwrap();
    for id in ids {
        assert_eq!(setup.status(id).await, InvoiceStatus::InReview);
    }
}

#[tokio::test]
async fn the_same_message_twice_changes_nothing() {
    let setup = Setup::new(Ok(extracted()));
    let event = files_arrived(&[key(setup.upload().await)]);
    handle(event.clone(), &setup.process).await.unwrap();
    handle(event, &setup.process).await.unwrap();
    assert_eq!(setup.reader.calls(), 1);
}

#[tokio::test]
async fn the_s3_test_event_does_nothing() {
    let setup = Setup::new(Ok(extracted()));
    let body = json!({ "Service": "Amazon S3", "Event": "s3:TestEvent", "Bucket": "invoices" });
    let event = sqs_event(&[body.to_string()]);
    assert!(handle(event, &setup.process).await.is_ok());
}

#[tokio::test]
async fn other_files_and_unknown_invoices_are_skipped() {
    let setup = Setup::new(Ok(extracted()));
    let id = setup.upload().await;
    let event = files_arrived(&[
        "invoices/notes.txt".into(),
        "invoices/abc.pdf".into(),
        format!("other/{id}.pdf"),
        format!("invoices/{}.pdf", id.0.simple()),
        key(InvoiceId::random()),
        key(id),
    ]);
    handle(event, &setup.process).await.unwrap();
    assert_eq!(setup.status(id).await, InvoiceStatus::InReview);
    assert_eq!(setup.reader.calls(), 1);
}

#[tokio::test]
async fn an_unavailable_service_fails_the_message_after_trying_every_file() {
    let setup = Setup::new(Err(AppError::Unavailable("timeout".into())));
    let ids = [setup.upload().await, setup.upload().await];
    let event = files_arrived(&ids.map(key));
    assert!(handle(event, &setup.process).await.is_err());
    assert_eq!(setup.reader.calls(), 2);
    assert_eq!(setup.status(ids[0]).await, InvoiceStatus::Pending);
}

#[tokio::test]
async fn a_message_that_is_not_from_s3_fails() {
    let setup = Setup::new(Ok(extracted()));
    for body in ["", "not json", "{}", r#"{"Event":"other"}"#] {
        let event = sqs_event(&[body.to_string()]);
        assert!(handle(event, &setup.process).await.is_err(), "{body}");
    }
}
