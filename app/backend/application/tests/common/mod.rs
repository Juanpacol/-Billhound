use std::sync::Mutex;

use async_trait::async_trait;
use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    AnalysisInfo, Correction, Decision, DuplicateReason, ExtractedInvoice, FailureReason, Flag,
    FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceStatus, ReadInfo, SupplierHistory,
    SupplierTaxId,
};
use billhound_fakes::FakeRepository;

/// Before each save, another worker saves the next invoice of `rivals` with
/// the same data.
#[derive(Default)]
pub struct BusyRepository {
    pub inner: FakeRepository,
    pub rivals: Mutex<Vec<InvoiceId>>,
}

impl BusyRepository {
    pub async fn let_a_rival_save(&self) {
        let rival = self.rivals.lock().unwrap().pop();
        if let Some(id) = rival {
            let data = InvoiceData::from_extracted(&extracted()).unwrap();
            let history = self.inner.supplier_history(&data.supplier_tax_id).await;
            let analysis = AnalysisInfo {
                read: ReadInfo {
                    model: "rival".into(),
                    prompt_version: "1".into(),
                    input_tokens: 0,
                    output_tokens: 0,
                },
                limits: FraudLimits::default(),
            };
            self.inner
                .save_analysis(id, &data, &[], &analysis, history.unwrap().version)
                .await
                .unwrap();
        }
    }
}

#[async_trait]
impl InvoiceRepository for BusyRepository {
    async fn create(&self, invoice: &Invoice) -> Result<(), AppError> {
        self.inner.create(invoice).await
    }

    async fn get(&self, id: InvoiceId) -> Result<Invoice, AppError> {
        self.inner.get(id).await
    }

    async fn list(&self, _: Option<InvoiceStatus>) -> Result<Vec<Invoice>, AppError> {
        unimplemented!()
    }

    async fn supplier_history(&self, tax_id: &SupplierTaxId) -> Result<SupplierHistory, AppError> {
        self.inner.supplier_history(tax_id).await
    }

    async fn save_analysis(
        &self,
        id: InvoiceId,
        data: &InvoiceData,
        flags: &[Flag],
        analysis: &AnalysisInfo,
        history_version: i64,
    ) -> Result<(), AppError> {
        self.let_a_rival_save().await;
        self.inner
            .save_analysis(id, data, flags, analysis, history_version)
            .await
    }

    async fn save_correction(
        &self,
        id: InvoiceId,
        correction: &Correction,
        flags: &[Flag],
        limits: FraudLimits,
        history_version: i64,
    ) -> Result<(), AppError> {
        self.let_a_rival_save().await;
        self.inner
            .save_correction(id, correction, flags, limits, history_version)
            .await
    }

    async fn mark_failed(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError> {
        self.let_a_rival_save().await;
        self.inner.mark_failed(id, reason).await
    }

    async fn save_decision(
        &self,
        _: InvoiceId,
        _: &InvoiceData,
        _: &Decision,
    ) -> Result<(), AppError> {
        unimplemented!()
    }
}

pub fn extracted() -> ExtractedInvoice {
    ExtractedInvoice {
        supplier_name: Some("Papelería Ejemplo".into()),
        supplier_tax_id: Some("B-00000001".into()),
        invoice_number: Some("F-101".into()),
        issue_date: Some("2026-01-31".into()),
        total: Some("1234.56".into()),
        currency: Some("EUR".into()),
        bank_account: None,
    }
}

pub fn duplicate_of(id: InvoiceId) -> Flag {
    Flag::Duplicate {
        matching_invoice: id,
        reason: DuplicateReason::SameNumber,
    }
}
