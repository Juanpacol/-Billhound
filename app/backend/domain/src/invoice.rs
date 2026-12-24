use std::fmt;

use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::{BankAccount, InvoiceNumber, Money, SupplierTaxId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InvoiceId(pub Uuid);

impl InvoiceId {
    pub fn random() -> Self {
        Self(Uuid::new_v4())
    }
}

impl fmt::Display for InvoiceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceStatus {
    /// Waiting for the file, or for the worker to process it.
    Pending,
    /// Ready for an analyst.
    InReview,
    /// Could not be read or checked.
    Failed,
    Approved,
    Rejected,
}

/// What the model read. It is not trusted yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractedInvoice {
    pub supplier_name: Option<String>,
    pub supplier_tax_id: Option<String>,
    pub invoice_number: Option<String>,
    pub issue_date: Option<String>,
    pub total: Option<String>,
    pub currency: Option<String>,
    pub bank_account: Option<String>,
}

/// Invoice data after the checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvoiceData {
    pub supplier_name: String,
    pub supplier_tax_id: SupplierTaxId,
    pub invoice_number: InvoiceNumber,
    pub issue_date: NaiveDate,
    pub total: Money,
    pub bank_account: Option<BankAccount>,
}

/// A warning for the analyst. It never decides anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flag {
    Duplicate {
        matching_invoice: InvoiceId,
        reason: DuplicateReason,
    },
    BankAccountChange {
        previous_account: BankAccount,
    },
    UnusualAmount {
        median: Money,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateReason {
    SameNumber,
    SameAmountAndDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureReason {
    Unreadable,
    InvalidData,
}

/// The final decision of an analyst.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub outcome: Outcome,
    pub analyst: String,
    pub note: Option<String>,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Approved,
    Rejected,
}

/// A change an analyst made to the data the model read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correction {
    pub before: InvoiceData,
    pub after: InvoiceData,
    pub analyst: String,
    pub corrected_at: DateTime<Utc>,
}

/// How the model read the invoice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadInfo {
    pub model: String,
    pub prompt_version: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
}

/// Limits of the unusual amount rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FraudLimits {
    /// A total above this many times the median raises a flag.
    pub times_median: u32,
    /// The rule needs at least this many approved invoices.
    pub min_approved_invoices: u32,
}

/// Starting values. They can change after testing.
impl Default for FraudLimits {
    fn default() -> Self {
        Self {
            times_median: 3,
            min_approved_invoices: 5,
        }
    }
}

/// Explains later how the flags of an invoice were made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalysisInfo {
    pub read: ReadInfo,
    pub limits: FraudLimits,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invoice {
    pub id: InvoiceId,
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub status: InvoiceStatus,
    pub data: Option<InvoiceData>,
    pub flags: Vec<Flag>,
    pub analysis: Option<AnalysisInfo>,
    /// Oldest first, so the first one shows what the model read.
    pub corrections: Vec<Correction>,
    pub failure: Option<FailureReason>,
    pub decision: Option<Decision>,
}

impl Invoice {
    /// A new invoice that waits for its file.
    pub fn pending(id: InvoiceId, file_name: String, created_at: DateTime<Utc>) -> Self {
        Self {
            id,
            file_name,
            created_at,
            status: InvoiceStatus::Pending,
            data: None,
            flags: Vec::new(),
            analysis: None,
            corrections: Vec::new(),
            failure: None,
            decision: None,
        }
    }
}
