use std::sync::Arc;

use billhound_domain::{Decision, InvoiceId, Outcome};
use chrono::Utc;

use crate::{AppError, ports::InvoiceRepository};

/// Records the final decision of an analyst.
pub struct DecideInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
}

impl DecideInvoice {
    /// The repository accepts only one decision, and only for an invoice in
    /// review. Checking it there also covers two analysts at the same time.
    pub async fn run(
        &self,
        id: InvoiceId,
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
        self.repository.save_decision(id, &decision).await
    }
}
