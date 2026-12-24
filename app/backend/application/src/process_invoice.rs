use std::{sync::Arc, time::Instant};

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

        let start = Instant::now();
        let pdf = self.storage.read_pdf(id).await;
        log_step(id, "download", start, &result_text(&pdf));
        let pdf = pdf?;

        let start = Instant::now();
        let answer = self.reader.read(&pdf).await;
        let used = answer.as_ref().ok().map(|(_, info)| info);
        tracing::info!(
            invoice_id = %id,
            step = "read",
            result = result_text(&answer),
            duration_ms = milliseconds(start),
            model = used.map(|info| info.model.as_str()),
            input_tokens = used.map(|info| info.input_tokens),
            output_tokens = used.map(|info| info.output_tokens),
        );
        let (extracted, read) = match answer {
            Err(AppError::Unreadable) => return self.fail(id, FailureReason::Unreadable).await,
            answer => answer?,
        };

        let start = Instant::now();
        let data = InvoiceData::from_extracted(&extracted);
        let result = if data.is_some() { "ok" } else { "invalid data" };
        log_step(id, "validate", start, result);
        let Some(data) = data else {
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
            let start = Instant::now();
            let history = self
                .repository
                .supplier_history(&data.supplier_tax_id)
                .await;
            let checked = history.map(|history| {
                let flags = check_fraud(data, &history, analysis.limits);
                (flags, history.version)
            });
            log_step(id, "check", start, &result_text(&checked));
            let (flags, version) = checked?;

            let start = Instant::now();
            let saved = self
                .repository
                .save_analysis(id, data, &flags, analysis, version)
                .await;
            log_step(id, "save", start, &result_text(&saved));
            match saved {
                Err(AppError::Conflict) if repeats < MAX_REPEATS => repeats += 1,
                saved => return ignore_finished(saved),
            }
        }
    }

    async fn fail(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError> {
        let start = Instant::now();
        let saved = self.repository.mark_failed(id, reason).await;
        log_step(id, "save", start, &result_text(&saved));
        ignore_finished(saved)
    }
}

/// `WrongStatus` means that another run finished this invoice first.
fn ignore_finished(result: Result<(), AppError>) -> Result<(), AppError> {
    match result {
        Err(AppError::WrongStatus) => Ok(()),
        result => result,
    }
}

/// One log line for each step. Never add the invoice data to it.
fn log_step(id: InvoiceId, step: &str, start: Instant, result: &str) {
    tracing::info!(invoice_id = %id, step, result, duration_ms = milliseconds(start));
}

fn milliseconds(start: Instant) -> u64 {
    start.elapsed().as_millis().try_into().unwrap_or(u64::MAX)
}

fn result_text<T>(result: &Result<T, AppError>) -> String {
    match result {
        Ok(_) => "ok".into(),
        Err(error) => error.to_string(),
    }
}
