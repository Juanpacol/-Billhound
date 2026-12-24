use std::sync::atomic::{AtomicUsize, Ordering};

use async_trait::async_trait;
use billhound_application::{AppError, ports::InvoiceReader};
use billhound_domain::{ExtractedInvoice, ReadInfo};

/// Returns the same answer for every file.
pub struct FakeReader {
    answer: Result<ExtractedInvoice, AppError>,
    calls: AtomicUsize,
}

impl FakeReader {
    pub fn new(answer: Result<ExtractedInvoice, AppError>) -> Self {
        Self {
            answer,
            calls: AtomicUsize::new(0),
        }
    }

    /// How many times it was asked to read a file.
    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl InvoiceReader for FakeReader {
    async fn read(&self, _pdf: &[u8]) -> Result<(ExtractedInvoice, ReadInfo), AppError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let info = ReadInfo {
            model: "fake".into(),
            prompt_version: "1".into(),
            input_tokens: 0,
            output_tokens: 0,
        };
        self.answer.clone().map(|invoice| (invoice, info))
    }
}
