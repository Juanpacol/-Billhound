//! Converts domain types to HTTP types, so the domain never knows about HTTP.

use billhound_contracts::{
    CorrectionDto, DecisionDto, DuplicateReasonDto, FailureReasonDto, FlagDto, InvoiceDataDto,
    InvoiceDetail, InvoiceStatusDto, InvoiceSummary, MoneyDto, OutcomeDto,
};
use billhound_domain::{
    Correction, Decision, DuplicateReason, ExtractedInvoice, FailureReason, Flag, Invoice,
    InvoiceData, InvoiceStatus, Money, Outcome,
};

pub fn summary(invoice: Invoice) -> InvoiceSummary {
    let data = invoice.data.map(data);
    InvoiceSummary {
        id: invoice.id.0,
        file_name: invoice.file_name,
        created_at: invoice.created_at,
        status: status(invoice.status),
        supplier_name: data.as_ref().map(|data| data.supplier_name.clone()),
        invoice_number: data.as_ref().map(|data| data.invoice_number.clone()),
        total: data.map(|data| data.total),
        flags: invoice.flags.into_iter().map(flag).collect(),
    }
}

pub fn detail(invoice: Invoice, pdf_url: Option<String>) -> InvoiceDetail {
    InvoiceDetail {
        id: invoice.id.0,
        file_name: invoice.file_name,
        created_at: invoice.created_at,
        status: status(invoice.status),
        data: invoice.data.map(data),
        flags: invoice.flags.into_iter().map(flag).collect(),
        corrections: invoice.corrections.into_iter().map(correction).collect(),
        failure: invoice.failure.map(failure),
        decision: invoice.decision.map(decision),
        pdf_url,
    }
}

pub fn domain_status(status: InvoiceStatusDto) -> InvoiceStatus {
    match status {
        InvoiceStatusDto::Pending => InvoiceStatus::Pending,
        InvoiceStatusDto::InReview => InvoiceStatus::InReview,
        InvoiceStatusDto::Failed => InvoiceStatus::Failed,
        InvoiceStatusDto::Approved => InvoiceStatus::Approved,
        InvoiceStatusDto::Rejected => InvoiceStatus::Rejected,
    }
}

pub fn domain_outcome(outcome: OutcomeDto) -> Outcome {
    match outcome {
        OutcomeDto::Approved => Outcome::Approved,
        OutcomeDto::Rejected => Outcome::Rejected,
    }
}

/// Uses the same checks as the data the model reads. Returns `None` if a value
/// is wrong.
pub fn domain_data(data: InvoiceDataDto) -> Option<InvoiceData> {
    let MoneyDto {
        minor_units,
        currency,
    } = data.total;
    // The checks expect text like 1234.56. A negative number becomes text that
    // they reject.
    let total = format!("{}.{:02}", minor_units / 100, minor_units % 100);
    InvoiceData::from_extracted(&ExtractedInvoice {
        supplier_name: Some(data.supplier_name),
        supplier_tax_id: Some(data.supplier_tax_id),
        invoice_number: Some(data.invoice_number),
        issue_date: Some(data.issue_date.to_string()),
        total: Some(total),
        currency: Some(currency),
        bank_account: data.bank_account,
    })
}

fn status(status: InvoiceStatus) -> InvoiceStatusDto {
    match status {
        InvoiceStatus::Pending => InvoiceStatusDto::Pending,
        InvoiceStatus::InReview => InvoiceStatusDto::InReview,
        InvoiceStatus::Failed => InvoiceStatusDto::Failed,
        InvoiceStatus::Approved => InvoiceStatusDto::Approved,
        InvoiceStatus::Rejected => InvoiceStatusDto::Rejected,
    }
}

fn data(data: InvoiceData) -> InvoiceDataDto {
    InvoiceDataDto {
        supplier_name: data.supplier_name,
        supplier_tax_id: data.supplier_tax_id.to_string(),
        invoice_number: data.invoice_number.to_string(),
        issue_date: data.issue_date,
        total: money(data.total),
        bank_account: data.bank_account.map(|account| account.to_string()),
    }
}

fn money(money: Money) -> MoneyDto {
    MoneyDto {
        minor_units: money.minor_units,
        currency: money.currency.to_string(),
    }
}

fn flag(flag: Flag) -> FlagDto {
    match flag {
        Flag::Duplicate {
            matching_invoice,
            reason,
        } => FlagDto::Duplicate {
            matching_invoice_id: matching_invoice.0,
            reason: match reason {
                DuplicateReason::SameNumber => DuplicateReasonDto::SameNumber,
                DuplicateReason::SameAmountAndDate => DuplicateReasonDto::SameAmountAndDate,
            },
        },
        Flag::BankAccountChange { previous_account } => FlagDto::BankAccountChange {
            previous_account: previous_account.to_string(),
        },
        Flag::UnusualAmount { median } => FlagDto::UnusualAmount {
            median: money(median),
        },
    }
}

fn correction(correction: Correction) -> CorrectionDto {
    CorrectionDto {
        before: data(correction.before),
        after: data(correction.after),
        analyst: correction.analyst,
        corrected_at: correction.corrected_at,
    }
}

fn failure(reason: FailureReason) -> FailureReasonDto {
    match reason {
        FailureReason::Unreadable => FailureReasonDto::Unreadable,
        FailureReason::InvalidData => FailureReasonDto::InvalidData,
    }
}

fn decision(decision: Decision) -> DecisionDto {
    DecisionDto {
        outcome: match decision.outcome {
            Outcome::Approved => OutcomeDto::Approved,
            Outcome::Rejected => OutcomeDto::Rejected,
        },
        analyst: decision.analyst,
        note: decision.note,
        decided_at: decision.decided_at,
    }
}
