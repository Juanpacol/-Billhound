// Each test file uses only some of these.
#![allow(dead_code)]

use std::sync::Arc;

use aws_lambda_events::sqs::SqsEvent;
use billhound_application::{AppError, ports::InvoiceRepository, process_invoice::ProcessInvoice};
use billhound_domain::{ExtractedInvoice, Invoice, InvoiceId, InvoiceStatus};
use billhound_fakes::{FakeReader, FakeRepository, FakeStorage};
use chrono::Utc;
use serde_json::{Value, json};

pub struct Setup {
    pub repository: Arc<FakeRepository>,
    pub storage: Arc<FakeStorage>,
    pub reader: Arc<FakeReader>,
    pub process: ProcessInvoice,
}

impl Setup {
    pub fn new(answer: Result<ExtractedInvoice, AppError>) -> Self {
        let repository = Arc::new(FakeRepository::default());
        let storage = Arc::new(FakeStorage::default());
        let reader = Arc::new(FakeReader::new(answer));
        Self {
            process: ProcessInvoice {
                repository: repository.clone(),
                storage: storage.clone(),
                reader: reader.clone(),
            },
            repository,
            storage,
            reader,
        }
    }

    /// A pending invoice whose PDF already arrived.
    pub async fn upload(&self) -> InvoiceId {
        let id = InvoiceId::random();
        let invoice = Invoice::pending(id, "private-name.pdf".into(), Utc::now());
        self.repository.create(&invoice).await.unwrap();
        self.storage.put(id, b"private-pdf".to_vec());
        id
    }

    pub async fn status(&self, id: InvoiceId) -> InvoiceStatus {
        self.repository.get(id).await.unwrap().status
    }
}

pub fn extracted() -> ExtractedInvoice {
    ExtractedInvoice {
        supplier_name: Some("Private Supplier".into()),
        supplier_tax_id: Some("PRIVATE-TAX-1".into()),
        invoice_number: Some("PRIVATE-101".into()),
        issue_date: Some("2026-01-31".into()),
        total: Some("98765.43".into()),
        currency: Some("EUR".into()),
        bank_account: Some("PRIVATE-ACCOUNT".into()),
    }
}

pub fn key(id: InvoiceId) -> String {
    format!("invoices/{id}.pdf")
}

/// The body that S3 sends when files arrive.
pub fn s3_body(keys: &[String]) -> Value {
    let records: Vec<_> = keys
        .iter()
        .map(|key| {
            json!({
                "eventSource": "aws:s3",
                "eventName": "ObjectCreated:Put",
                "s3": { "bucket": { "name": "invoices" }, "object": { "key": key, "size": 11 } }
            })
        })
        .collect();
    json!({ "Records": records })
}

/// What Lambda receives from SQS, with one message for each body.
pub fn sqs_event(bodies: &[String]) -> SqsEvent {
    let records: Vec<_> = bodies
        .iter()
        .map(|body| json!({ "messageId": "1", "body": body, "eventSource": "aws:sqs" }))
        .collect();
    serde_json::from_value(json!({ "Records": records })).unwrap()
}

pub fn files_arrived(keys: &[String]) -> SqsEvent {
    sqs_event(&[s3_body(keys).to_string()])
}
