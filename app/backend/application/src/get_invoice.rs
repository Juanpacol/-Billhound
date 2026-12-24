use std::sync::Arc;

use billhound_domain::{Invoice, InvoiceId, InvoiceStatus};

use crate::{
    AppError,
    ports::{InvoiceRepository, InvoiceStorage},
};

/// Shows one invoice.
pub struct GetInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
    pub storage: Arc<dyn InvoiceStorage>,
}

impl GetInvoice {
    /// Returns the invoice and a link to its PDF. A pending invoice has no
    /// link, because its file may not have arrived.
    pub async fn run(&self, id: InvoiceId) -> Result<(Invoice, Option<String>), AppError> {
        let invoice = self.repository.get(id).await?;
        let pdf_url = match invoice.status {
            InvoiceStatus::Pending => None,
            _ => Some(self.storage.download_url(id).await?),
        };
        Ok((invoice, pdf_url))
    }
}
