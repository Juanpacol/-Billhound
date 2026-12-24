use std::sync::Arc;

use billhound_domain::{Invoice, InvoiceStatus};

use crate::{AppError, ports::InvoiceRepository};

/// Lists the newest invoices.
pub struct ListInvoices {
    pub repository: Arc<dyn InvoiceRepository>,
}

impl ListInvoices {
    pub async fn run(&self, status: Option<InvoiceStatus>) -> Result<Vec<Invoice>, AppError> {
        self.repository.list(status).await
    }
}
