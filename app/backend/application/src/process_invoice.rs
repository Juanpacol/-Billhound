use std::sync::Arc;

use billhound_domain::{
    AnalysisInfo, FailureReason, FraudLimits, InvoiceData, InvoiceId, InvoiceStatus,
    fraud::check_fraud,
};

use crate::{
    AppError,
    ports::{InvoiceReader, InvoiceRepository, InvoiceStorage},
};

/// How many times to repeat the fraud check when the history changes.
const MAX_REPEATS: u32 = 3;

/// Reads an uploaded invoice, checks it and leaves it ready for an analyst.
pub struct ProcessInvoice {
    pub repository: Arc<dyn InvoiceRepository>,
    pub storage: Arc<dyn InvoiceStorage>,
    pub reader: Arc<dyn InvoiceReader>,
}

impl ProcessInvoice {
    /// It is safe to run it twice for the same invoice. An error means that
    /// the invoice did not change and can be tried again.
    pub async fn run(&self, id: InvoiceId) -> Result<(), AppError> {
        if self.repository.get(id).await?.status != InvoiceStatus::Pending {
            return Ok(());
        }

        let pdf = self.storage.read_pdf(id).await?;
        let (extracted, read) = match self.reader.read(&pdf).await {
            Err(AppError::Unreadable) => return self.fail(id, FailureReason::Unreadable).await,
            answer => answer?,
        };
        let Some(data) = InvoiceData::from_extracted(&extracted) else {
            return self.fail(id, FailureReason::InvalidData).await;
        };

        let limits = FraudLimits::default();
        self.check_and_save(id, &data, &AnalysisInfo { read, limits })
            .await
    }

    /// Another invoice of the supplier can arrive between loading the history
    /// and saving. Then the check runs again with the new history, but the
    /// model does not read the file again.
    async fn check_and_save(
        &self,
        id: InvoiceId,
        data: &InvoiceData,
        analysis: &AnalysisInfo,
    ) -> Result<(), AppError> {
        let mut repeats = 0;
        loop {
            let history = self
                .repository
                .supplier_history(&data.supplier_tax_id)
                .await?;
            let flags = check_fraud(data, &history, analysis.limits);
            let saved = self
                .repository
                .save_analysis(id, data, &flags, analysis, history.version)
                .await;
            match saved {
                Err(AppError::Conflict) if repeats < MAX_REPEATS => repeats += 1,
                saved => return ignore_finished(saved),
            }
        }
    }

    async fn fail(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError> {
        ignore_finished(self.repository.mark_failed(id, reason).await)
    }
}

/// `WrongStatus` means that another run finished this invoice first.
fn ignore_finished(result: Result<(), AppError>) -> Result<(), AppError> {
    match result {
        Err(AppError::WrongStatus) => Ok(()),
        result => result,
    }
}
