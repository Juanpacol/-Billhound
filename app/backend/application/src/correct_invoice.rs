use std::sync::Arc;

use billhound_domain::{
    Correction, FraudLimits, InvoiceData, InvoiceId, InvoiceStatus, fraud::check_fraud,
};
use chrono::Utc;

use crate::{AppError, MAX_REPEATS, ports::InvoiceRepository};

/// Corrects fields the model misread and checks for fraud again.
pub struct CorrectInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
}

impl CorrectInvoice {
    /// `seen` is the data the analyst was looking at. Returns `Conflict` if it
    /// is no longer the current data, so nobody overwrites a change by accident.
    pub async fn run(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        after: &InvoiceData,
        analyst: &str,
    ) -> Result<(), AppError> {
        let mut repeats = 0;
        loop {
            match self.try_once(id, seen, after, analyst).await {
                // The supplier has a new invoice, so check again with it.
                Err(AppError::Conflict) if repeats < MAX_REPEATS => repeats += 1,
                result => return result,
            }
        }
    }

    async fn try_once(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        after: &InvoiceData,
        analyst: &str,
    ) -> Result<(), AppError> {
        let invoice = self.repository.get(id).await?;
        if invoice.status != InvoiceStatus::InReview {
            return Err(AppError::WrongStatus);
        }
        // Keep the saved data and not `seen`, which can have other punctuation.
        let before = invoice
            .data
            .filter(|current| current == seen)
            .ok_or(AppError::Conflict)?;

        let mut history = self
            .repository
            .supplier_history(&after.supplier_tax_id)
            .await?;
        // Without this, the invoice would be a duplicate of itself.
        history.invoices.retain(|past| past.id != id);
        let limits = FraudLimits::default();
        let flags = check_fraud(after, &history, limits);

        let correction = Correction {
            before,
            after: after.clone(),
            analyst: analyst.to_owned(),
            corrected_at: Utc::now(),
        };
        self.repository
            .save_correction(id, &correction, &flags, limits, history.version)
            .await
    }
}
