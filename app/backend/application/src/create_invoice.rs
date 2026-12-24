use std::sync::Arc;

use billhound_domain::{Invoice, InvoiceId};
use chrono::Utc;

use crate::{
    AppError,
    ports::{InvoiceRepository, InvoiceStorage},
};

/// Creates an invoice that waits for its PDF.
pub struct CreateInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
    pub storage: Arc<dyn InvoiceStorage>,
}

impl CreateInvoice {
    /// Returns the ID and the link to upload the PDF. The invoice is saved
    /// first, so a file never arrives for an invoice that does not exist.
    pub async fn run(&self, file_name: String) -> Result<(InvoiceId, String), AppError> {
        let id = InvoiceId::random();
        let invoice = Invoice::pending(id, file_name, Utc::now());
        self.repository.create(&invoice).await?;
        let upload_url = self.storage.upload_url(id).await?;
        Ok((id, upload_url))
    }
}
