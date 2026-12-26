//! Data the HTTP API sends and receives.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateInvoiceRequest {
    /// Only for display. It never becomes part of the storage path.
    #[schema(min_length = 1, max_length = 200)]
    pub file_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CreateInvoiceResponse {
    pub id: Uuid,
    /// Send the PDF here with PUT and content type application/pdf.
    pub upload_url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct InvoiceList {
    /// The newest 100 invoices, newest first.
    pub invoices: Vec<InvoiceSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct InvoiceSummary {
    pub id: Uuid,
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub status: InvoiceStatusDto,
    pub supplier_name: Option<String>,
    pub invoice_number: Option<String>,
    pub total: Option<MoneyDto>,
    pub flags: Vec<FlagDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct InvoiceDetail {
    pub id: Uuid,
    pub file_name: String,
    pub created_at: DateTime<Utc>,
    pub status: InvoiceStatusDto,
    pub data: Option<InvoiceDataDto>,
    pub flags: Vec<FlagDto>,
    /// Oldest first, so the first one shows what the model read.
    pub corrections: Vec<CorrectionDto>,
    pub failure: Option<FailureReasonDto>,
    pub decision: Option<DecisionDto>,
    /// A short-lived link. Missing while the invoice is pending.
    pub pdf_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatusDto {
    Pending,
    InReview,
    Failed,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InvoiceDataDto {
    pub supplier_name: String,
    pub supplier_tax_id: String,
    pub invoice_number: String,
    pub issue_date: NaiveDate,
    pub total: MoneyDto,
    pub bank_account: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MoneyDto {
    /// The amount in hundredths, so 12.34 is 1234.
    pub minor_units: i64,
    /// Three-letter code, like EUR.
    #[schema(min_length = 3, max_length = 3)]
    pub currency: String,
}

/// A warning for the analyst. It never decides anything.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FlagDto {
    Duplicate {
        matching_invoice_id: Uuid,
        reason: DuplicateReasonDto,
    },
    BankAccountChange {
        previous_account: String,
    },
    UnusualAmount {
        median: MoneyDto,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateReasonDto {
    SameNumber,
    SameAmountAndDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FailureReasonDto {
    Unreadable,
    InvalidData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CorrectionRequest {
    /// The data the analyst was looking at. If it is no longer the current
    /// data, the API answers 409 with conflict.
    pub before: InvoiceDataDto,
    /// All the fields with their final values.
    pub after: InvoiceDataDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CorrectionDto {
    pub before: InvoiceDataDto,
    pub after: InvoiceDataDto,
    pub analyst: String,
    pub corrected_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DecisionRequest {
    pub outcome: OutcomeDto,
    /// The data the analyst was looking at. If it is no longer the current
    /// data, the API answers 409 with conflict.
    pub seen: InvoiceDataDto,
    #[schema(max_length = 1000)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct DecisionDto {
    pub outcome: OutcomeDto,
    pub analyst: String,
    pub note: Option<String>,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeDto {
    Approved,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct ErrorBody {
    /// The web app translates it. The API never sends error details.
    pub code: ErrorCode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidRequest,
    Unauthorized,
    NotFound,
    WrongStatus,
    Conflict,
    Unavailable,
}
