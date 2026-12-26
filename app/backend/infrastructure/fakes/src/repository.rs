use std::{collections::HashMap, sync::Mutex};

use async_trait::async_trait;
use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    AnalysisInfo, Correction, Decision, FailureReason, Flag, FraudLimits, Invoice, InvoiceData,
    InvoiceId, InvoiceStatus, Outcome, PastInvoice, SupplierHistory, SupplierTaxId,
};

use crate::samples;

/// Keeps invoices in memory. The default one is empty.
#[derive(Default)]
pub struct FakeRepository {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    invoices: HashMap<InvoiceId, Invoice>,
    versions: HashMap<SupplierTaxId, i64>,
}

impl State {
    fn invoice_in(
        &mut self,
        id: InvoiceId,
        status: InvoiceStatus,
    ) -> Result<&mut Invoice, AppError> {
        let invoice = self.invoices.get_mut(&id).ok_or(AppError::NotFound)?;
        if invoice.status != status {
            return Err(AppError::WrongStatus);
        }
        Ok(invoice)
    }

    fn version(&self, tax_id: &SupplierTaxId) -> i64 {
        self.versions.get(tax_id).copied().unwrap_or(0)
    }

    fn raise_version(&mut self, tax_id: &SupplierTaxId) {
        *self.versions.entry(tax_id.clone()).or_default() += 1;
    }
}

impl FakeRepository {
    /// Starts with sample invoices in every status.
    pub fn with_samples() -> Self {
        let mut state = State::default();
        for invoice in samples::invoices() {
            if let Some(data) = &invoice.data {
                state.raise_version(&data.supplier_tax_id);
            }
            state.invoices.insert(invoice.id, invoice);
        }
        Self {
            state: Mutex::new(state),
        }
    }
}

#[async_trait]
impl InvoiceRepository for FakeRepository {
    async fn create(&self, invoice: &Invoice) -> Result<(), AppError> {
        let mut state = self.state.lock().unwrap();
        state.invoices.insert(invoice.id, invoice.clone());
        Ok(())
    }

    async fn get(&self, id: InvoiceId) -> Result<Invoice, AppError> {
        let state = self.state.lock().unwrap();
        state.invoices.get(&id).cloned().ok_or(AppError::NotFound)
    }

    async fn list(&self, status: Option<InvoiceStatus>) -> Result<Vec<Invoice>, AppError> {
        let state = self.state.lock().unwrap();
        let mut invoices: Vec<_> = state
            .invoices
            .values()
            .filter(|invoice| status.is_none_or(|status| invoice.status == status))
            .cloned()
            .collect();
        invoices.sort_by_key(|invoice| std::cmp::Reverse(invoice.created_at));
        invoices.truncate(100);
        Ok(invoices)
    }

    async fn supplier_history(&self, tax_id: &SupplierTaxId) -> Result<SupplierHistory, AppError> {
        let state = self.state.lock().unwrap();
        let mut invoices: Vec<_> = state
            .invoices
            .values()
            .filter_map(|invoice| Some((invoice, invoice.data.as_ref()?)))
            .filter(|(_, data)| data.supplier_tax_id == *tax_id)
            .collect();
        invoices.sort_by_key(|(invoice, _)| invoice.created_at);
        Ok(SupplierHistory {
            version: state.version(tax_id),
            invoices: invoices
                .into_iter()
                .map(|(invoice, data)| PastInvoice {
                    id: invoice.id,
                    data: data.clone(),
                    status: invoice.status,
                    decided_at: invoice.decision.as_ref().map(|d| d.decided_at),
                })
                .collect(),
        })
    }

    async fn save_analysis(
        &self,
        id: InvoiceId,
        data: &InvoiceData,
        flags: &[Flag],
        analysis: &AnalysisInfo,
        history_version: i64,
    ) -> Result<(), AppError> {
        let mut state = self.state.lock().unwrap();
        let version = state.version(&data.supplier_tax_id);
        let invoice = state.invoice_in(id, InvoiceStatus::Pending)?;
        if version != history_version {
            return Err(AppError::Conflict);
        }
        invoice.status = InvoiceStatus::InReview;
        invoice.data = Some(data.clone());
        invoice.flags = flags.to_vec();
        invoice.analysis = Some(analysis.clone());
        state.raise_version(&data.supplier_tax_id);
        Ok(())
    }

    async fn save_correction(
        &self,
        id: InvoiceId,
        correction: &Correction,
        flags: &[Flag],
        limits: FraudLimits,
        history_version: i64,
    ) -> Result<(), AppError> {
        let old_supplier = &correction.before.supplier_tax_id;
        let new_supplier = &correction.after.supplier_tax_id;
        let mut state = self.state.lock().unwrap();
        let version = state.version(new_supplier);
        let invoice = state.invoice_in(id, InvoiceStatus::InReview)?;
        if version != history_version || invoice.data.as_ref() != Some(&correction.before) {
            return Err(AppError::Conflict);
        }
        invoice.data = Some(correction.after.clone());
        invoice.flags = flags.to_vec();
        invoice.corrections.push(correction.clone());
        if let Some(analysis) = &mut invoice.analysis {
            analysis.limits = limits;
        }
        state.raise_version(new_supplier);
        if old_supplier != new_supplier {
            state.raise_version(old_supplier);
        }
        Ok(())
    }

    async fn mark_failed(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError> {
        let mut state = self.state.lock().unwrap();
        let invoice = state.invoice_in(id, InvoiceStatus::Pending)?;
        invoice.status = InvoiceStatus::Failed;
        invoice.failure = Some(reason);
        Ok(())
    }

    async fn save_decision(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        decision: &Decision,
    ) -> Result<(), AppError> {
        let mut state = self.state.lock().unwrap();
        let invoice = state.invoice_in(id, InvoiceStatus::InReview)?;
        if invoice.data.as_ref() != Some(seen) {
            return Err(AppError::Conflict);
        }
        invoice.status = match decision.outcome {
            Outcome::Approved => InvoiceStatus::Approved,
            Outcome::Rejected => InvoiceStatus::Rejected,
        };
        invoice.decision = Some(decision.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_repository;

    #[tokio::test]
    async fn follows_the_repository_rules() {
        let repository = FakeRepository::default();
        check_repository(&repository).await;
        // A real database keeps the invoices of earlier runs.
        check_repository(&repository).await;
    }

    #[tokio::test]
    async fn follows_the_repository_rules_with_samples() {
        check_repository(&FakeRepository::with_samples()).await;
    }

    #[tokio::test]
    async fn samples_cover_every_status() {
        let repository = FakeRepository::with_samples();
        for status in [
            InvoiceStatus::Pending,
            InvoiceStatus::InReview,
            InvoiceStatus::Failed,
            InvoiceStatus::Approved,
            InvoiceStatus::Rejected,
        ] {
            let invoices = repository.list(Some(status)).await.unwrap();
            assert!(!invoices.is_empty(), "{status:?}");
        }
    }
}
