//! Turns database rows into domain types.

use std::error::Error;

use billhound_domain::{
    AnalysisInfo, BankAccount, Correction, Currency, Decision, DuplicateReason, FailureReason,
    Flag, FraudLimits, Invoice, InvoiceData, InvoiceId, InvoiceNumber, InvoiceStatus, Money,
    Outcome, PastInvoice, ReadInfo, SupplierTaxId,
};
use sqlx::{Row, postgres::PgRow};

type Result<T> = std::result::Result<T, sqlx::Error>;

/// Expects a row of invoices joined with its decision. The flags and the
/// corrections come from other tables.
pub fn invoice(row: &PgRow) -> Result<Invoice> {
    Ok(Invoice {
        id: InvoiceId(row.try_get("id")?),
        file_name: row.try_get("file_name")?,
        created_at: row.try_get("created_at")?,
        status: status(row.try_get("status")?)?,
        data: data(row, "")?,
        flags: Vec::new(),
        analysis: analysis(row)?,
        corrections: Vec::new(),
        failure: row
            .try_get::<Option<&str>, _>("failure")?
            .map(failure)
            .transpose()?,
        decision: decision(row)?,
    })
}

/// Expects the same row as `invoice`.
pub fn past_invoice(row: &PgRow) -> Result<PastInvoice> {
    let invoice = invoice(row)?;
    Ok(PastInvoice {
        id: invoice.id,
        data: invoice.data.ok_or_else(|| unexpected("supplier_name"))?,
        status: invoice.status,
        decided_at: invoice.decision.map(|decision| decision.decided_at),
    })
}

pub fn flag(row: &PgRow) -> Result<Flag> {
    Ok(match row.try_get("kind")? {
        "duplicate" => Flag::Duplicate {
            matching_invoice: InvoiceId(row.try_get("matching_invoice_id")?),
            reason: match row.try_get("duplicate_reason")? {
                "same_number" => DuplicateReason::SameNumber,
                "same_amount_and_date" => DuplicateReason::SameAmountAndDate,
                _ => return Err(unexpected("duplicate_reason")),
            },
        },
        "bank_account_change" => Flag::BankAccountChange {
            previous_account: BankAccount::new(row.try_get("previous_account")?)
                .ok_or_else(|| unexpected("previous_account"))?,
        },
        "unusual_amount" => Flag::UnusualAmount {
            median: Money {
                minor_units: row.try_get("median_minor_units")?,
                currency: currency(row.try_get("median_currency")?)?,
            },
        },
        _ => return Err(unexpected("kind")),
    })
}

pub fn correction(row: &PgRow) -> Result<Correction> {
    Ok(Correction {
        before: data(row, "before_")?.ok_or_else(|| unexpected("before"))?,
        after: data(row, "after_")?.ok_or_else(|| unexpected("after"))?,
        analyst: row.try_get("analyst")?,
        corrected_at: row.try_get("corrected_at")?,
    })
}

pub fn status_text(status: InvoiceStatus) -> &'static str {
    match status {
        InvoiceStatus::Pending => "pending",
        InvoiceStatus::InReview => "in_review",
        InvoiceStatus::Failed => "failed",
        InvoiceStatus::Approved => "approved",
        InvoiceStatus::Rejected => "rejected",
    }
}

fn status(text: &str) -> Result<InvoiceStatus> {
    Ok(match text {
        "pending" => InvoiceStatus::Pending,
        "in_review" => InvoiceStatus::InReview,
        "failed" => InvoiceStatus::Failed,
        "approved" => InvoiceStatus::Approved,
        "rejected" => InvoiceStatus::Rejected,
        _ => return Err(unexpected("status")),
    })
}

pub fn reason_text(reason: DuplicateReason) -> &'static str {
    match reason {
        DuplicateReason::SameNumber => "same_number",
        DuplicateReason::SameAmountAndDate => "same_amount_and_date",
    }
}

pub fn failure_text(reason: FailureReason) -> &'static str {
    match reason {
        FailureReason::Unreadable => "unreadable",
        FailureReason::InvalidData => "invalid_data",
    }
}

fn failure(text: &str) -> Result<FailureReason> {
    Ok(match text {
        "unreadable" => FailureReason::Unreadable,
        "invalid_data" => FailureReason::InvalidData,
        _ => return Err(unexpected("failure")),
    })
}

/// The invoice data has the same columns in two tables, with or without a
/// prefix. Returns `None` if the invoice has no data yet.
pub fn data(row: &PgRow, prefix: &str) -> Result<Option<InvoiceData>> {
    let column = |name: &str| format!("{prefix}{name}");
    let Some(supplier_name) = row.try_get(column("supplier_name").as_str())? else {
        return Ok(None);
    };
    Ok(Some(InvoiceData {
        supplier_name,
        supplier_tax_id: SupplierTaxId::new(row.try_get(column("supplier_tax_id").as_str())?)
            .ok_or_else(|| unexpected("supplier_tax_id"))?,
        invoice_number: InvoiceNumber::new(row.try_get(column("invoice_number").as_str())?)
            .ok_or_else(|| unexpected("invoice_number"))?,
        issue_date: row.try_get(column("issue_date").as_str())?,
        total: Money {
            minor_units: row.try_get(column("total_minor_units").as_str())?,
            currency: currency(row.try_get(column("currency").as_str())?)?,
        },
        bank_account: row
            .try_get::<Option<&str>, _>(column("bank_account").as_str())?
            .and_then(BankAccount::new),
    }))
}

fn currency(text: &str) -> Result<Currency> {
    Currency::new(text).ok_or_else(|| unexpected("currency"))
}

fn analysis(row: &PgRow) -> Result<Option<AnalysisInfo>> {
    let Some(model) = row.try_get("model")? else {
        return Ok(None);
    };
    Ok(Some(AnalysisInfo {
        read: ReadInfo {
            model,
            prompt_version: row.try_get("prompt_version")?,
            input_tokens: small_number(row, "input_tokens")?,
            output_tokens: small_number(row, "output_tokens")?,
        },
        limits: FraudLimits {
            times_median: small_number(row, "times_median")?,
            min_approved_invoices: small_number(row, "min_approved_invoices")?,
        },
    }))
}

fn decision(row: &PgRow) -> Result<Option<Decision>> {
    let outcome = match row.try_get("outcome")? {
        None => return Ok(None),
        Some("approved") => Outcome::Approved,
        Some("rejected") => Outcome::Rejected,
        Some(_) => return Err(unexpected("outcome")),
    };
    Ok(Some(Decision {
        outcome,
        analyst: row.try_get("analyst")?,
        note: row.try_get("note")?,
        decided_at: row.try_get("decided_at")?,
    }))
}

/// PostgreSQL has no unsigned numbers, so these are saved as BIGINT.
fn small_number(row: &PgRow, column: &str) -> Result<u32> {
    let number: i64 = row.try_get(column)?;
    number.try_into().map_err(|_| unexpected(column))
}

/// The value is not in the text, because it can be private.
fn unexpected(column: &str) -> sqlx::Error {
    let error: Box<dyn Error + Send + Sync> = format!("unexpected value in {column}").into();
    sqlx::Error::Decode(error)
}
