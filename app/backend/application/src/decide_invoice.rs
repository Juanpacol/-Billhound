use std::sync::Arc;

use billhound_domain::{Decision, InvoiceData, InvoiceId, Outcome};
use chrono::Utc;

use crate::{AppError, ports::InvoiceRepository};

/// Records the final decision of an analyst.
pub struct DecideInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
}

impl DecideInvoice {
    /// `seen` is the data the analyst was looking at. The repository accepts
    /// only one decision, for an invoice in review that still has that data.
    /// Checking it there also covers two analysts at the same time.
    pub async fn run(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        outcome: Outcome,
        note: Option<String>,
        analyst: String,
    ) -> Result<(), AppError> {
        let decision = Decision {
            outcome,
            analyst,
            note,
            decided_at: Utc::now(),
        };
        self.repository.save_decision(id, seen, &decision).await
    }
}
