//! Queue worker. S3 tells SQS that a PDF arrived, and SQS calls this.

use std::error::Error;

use aws_lambda_events::sqs::SqsEvent;
use billhound_application::{AppError, process_invoice::ProcessInvoice};
use billhound_domain::InvoiceId;
use serde::Deserialize;
use uuid::Uuid;

/// The parts of the S3 message that the worker needs.
#[derive(Deserialize)]
struct S3Message {
    #[serde(rename = "Records")]
    records: Option<Vec<Record>>,
    #[serde(rename = "Event")]
    event: Option<String>,
}

#[derive(Deserialize)]
struct Record {
    s3: S3,
}

#[derive(Deserialize)]
struct S3 {
    object: Object,
}

#[derive(Deserialize)]
struct Object {
    key: String,
}

/// Processes every file in the event, even if one fails. An error makes SQS
/// send the event again later, which is safe for the files already processed.
pub async fn handle(
    event: SqsEvent,
    process: &ProcessInvoice,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut failed = None;
    for message in event.records {
        for key in keys(message.body.as_deref().unwrap_or_default())? {
            // The key is never logged, because anyone can choose its text.
            let Some(id) = invoice_id(&key) else {
                tracing::warn!("skipped a file that is not an invoice");
                continue;
            };
            match process.run(id).await {
                Ok(()) => {}
                Err(AppError::NotFound) => {
                    tracing::warn!(invoice_id = %id, "skipped an invoice that does not exist");
                }
                Err(error) => {
                    tracing::error!(invoice_id = %id, %error, "the invoice will be tried again");
                    failed = Some(error);
                }
            }
        }
    }
    match failed {
        Some(error) => Err(error.into()),
        None => Ok(()),
    }
}

fn keys(body: &str) -> Result<Vec<String>, &'static str> {
    const WRONG: &str = "the message is not an S3 event";
    let message: S3Message = serde_json::from_str(body).map_err(|_| WRONG)?;
    match message.records {
        Some(records) => Ok(records.into_iter().map(|r| r.s3.object.key).collect()),
        // S3 sends this once, when the queue is connected to the bucket.
        None if message.event.as_deref() == Some("s3:TestEvent") => Ok(Vec::new()),
        None => Err(WRONG),
    }
}

/// The key of an invoice is invoices/INVOICE_ID.pdf.
fn invoice_id(key: &str) -> Option<InvoiceId> {
    let name = key.strip_prefix("invoices/")?.strip_suffix(".pdf")?;
    let id = Uuid::try_parse(name).ok()?;
    // The parser accepts other forms of the same ID, but they are other files.
    (id.to_string() == name).then_some(InvoiceId(id))
}
