//! What the use cases need from outside. The infrastructure implements it.

use async_trait::async_trait;
use billhound_domain::{
    AnalysisInfo, Correction, Decision, ExtractedInvoice, FailureReason, Flag, FraudLimits,
    Invoice, InvoiceData, InvoiceId, InvoiceStatus, ReadInfo, SupplierHistory, SupplierTaxId,
};

use crate::AppError;

/// Any method that takes an ID returns `NotFound` if the invoice does not exist.
#[async_trait]
pub trait InvoiceRepository: Send + Sync {
    async fn create(&self, invoice: &Invoice) -> Result<(), AppError>;

    async fn get(&self, id: InvoiceId) -> Result<Invoice, AppError>;

    /// The newest 100 invoices, newest first.
    async fn list(&self, status: Option<InvoiceStatus>) -> Result<Vec<Invoice>, AppError>;

    /// Every invoice of the supplier that has data, whatever its status,
    /// oldest first.
    async fn supplier_history(&self, tax_id: &SupplierTaxId) -> Result<SupplierHistory, AppError>;

    /// Moves a `Pending` invoice to `InReview`, or returns `WrongStatus`.
    /// Returns `Conflict` if the supplier is no longer at `history_version`.
    async fn save_analysis(
        &self,
        id: InvoiceId,
        data: &InvoiceData,
        flags: &[Flag],
        analysis: &AnalysisInfo,
        history_version: i64,
    ) -> Result<(), AppError>;

    /// Replaces the data, flags and limits of an `InReview` invoice, or returns
    /// `WrongStatus`. `history_version` belongs to the supplier in
    /// `correction.after`. Returns `Conflict` if that supplier changed, or if
    /// `correction.before` is not the current data.
    async fn save_correction(
        &self,
        id: InvoiceId,
        correction: &Correction,
        flags: &[Flag],
        limits: FraudLimits,
        history_version: i64,
    ) -> Result<(), AppError>;

    /// Moves a `Pending` invoice to `Failed`, or returns `WrongStatus`.
    async fn mark_failed(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError>;

    /// Closes an `InReview` invoice, or returns `WrongStatus`. Returns
    /// `Conflict` if `seen` is not the current data.
    async fn save_decision(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        decision: &Decision,
    ) -> Result<(), AppError>;
}

#[async_trait]
pub trait InvoiceStorage: Send + Sync {
    /// A short-lived link where the browser sends the PDF.
    async fn upload_url(&self, id: InvoiceId) -> Result<String, AppError>;

    /// A short-lived link to open the PDF.
    async fn download_url(&self, id: InvoiceId) -> Result<String, AppError>;

    async fn read_pdf(&self, id: InvoiceId) -> Result<Vec<u8>, AppError>;
}

#[async_trait]
pub trait InvoiceReader: Send + Sync {
    /// Returns `Unreadable` if the file is not an invoice.
    async fn read(&self, pdf: &[u8]) -> Result<(ExtractedInvoice, ReadInfo), AppError>;
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    /// Does not compile if a port stops working as a shared trait object.
    #[allow(dead_code)]
    fn ports_can_be_shared(
        _: Arc<dyn InvoiceRepository>,
        _: Arc<dyn InvoiceStorage>,
        _: Arc<dyn InvoiceReader>,
    ) {
    }
}
