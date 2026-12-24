//! Business rules. This crate depends on no AWS, SQL or HTTP library.

pub mod fraud;
pub mod validation;

mod history;
mod invoice;
mod money;
mod text;

pub use history::{PastInvoice, SupplierHistory};
pub use invoice::{
    AnalysisInfo, Correction, Decision, DuplicateReason, ExtractedInvoice, FailureReason, Flag,
    FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceStatus, Outcome, ReadInfo,
};
pub use money::{Currency, Money};
pub use text::{BankAccount, InvoiceNumber, SupplierTaxId};
