use chrono::{DateTime, Utc};

use crate::{InvoiceData, InvoiceId, InvoiceStatus};

/// Everything the fraud rules know about a supplier.
/// The default value is a new supplier: version 0 and no invoices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupplierHistory {
    /// Goes up when an invoice is added or corrected, so a stale copy can be
    /// detected. A decision does not change it.
    pub version: i64,
    /// Oldest first.
    pub invoices: Vec<PastInvoice>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PastInvoice {
    pub id: InvoiceId,
    pub data: InvoiceData,
    pub status: InvoiceStatus,
    pub decided_at: Option<DateTime<Utc>>,
}
