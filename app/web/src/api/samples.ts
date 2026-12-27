import type { InvoiceData, InvoiceDetail } from "./api.ts";

const OLD_ACCOUNT = "ES00 0000 0000 0000 0000 1111";
const NEW_ACCOUNT = "ES00 0000 0000 0000 0000 9999";
const HOUR = 60 * 60 * 1000;

/** Invented invoices that cover every status and every flag. */
export function sampleInvoices(): InvoiceDetail[] {
  const approved = sample(1, 200, {
    status: "approved",
    data: office("P-2026-001", 24_200),
    decision: { outcome: "approved", analyst: "ana", note: "Checked by phone", decided_at: hoursAgo(190) },
  });
  const duplicate = sample(2, 48, {
    status: "in_review",
    data: office("P2026/001", 24_200),
    flags: [{ type: "duplicate", matching_invoice_id: approved.id, reason: "same_number" }],
  });
  const newAccount = sample(3, 30, {
    status: "in_review",
    data: { ...office("P-2026-006", 26_015), bank_account: NEW_ACCOUNT },
    flags: [{ type: "bank_account_change", previous_account: OLD_ACCOUNT }],
  });
  const unusual = sample(4, 26, {
    status: "in_review",
    data: office("P-2026-007", 123_456),
    flags: [{ type: "unusual_amount", median: { minor_units: 24_805, currency: "EUR" } }],
  });
  const misread = { ...cleaning(), supplier_name: "Pretend Cleaning Servces" };
  const corrected = sample(5, 20, {
    status: "in_review",
    data: cleaning(),
    corrections: [{ before: misread, after: cleaning(), analyst: "eva", corrected_at: hoursAgo(5) }],
  });
  const rejected = sample(6, 120, {
    status: "rejected",
    data: { ...cleaning(), invoice_number: "7702" },
    decision: { outcome: "rejected", analyst: "eva", note: null, decided_at: hoursAgo(100) },
  });
  const unreadable = sample(7, 10, { status: "failed", failure: "unreadable" });
  const invalid = sample(8, 8, { status: "failed", failure: "invalid_data" });
  // Pending for so long that the list says it is late.
  const late = sample(9, 2, {});

  return [approved, duplicate, newAccount, unusual, corrected, rejected, unreadable, invalid, late];
}

/** What the fake reads from any PDF. */
export function readData(fileName: string): InvoiceData {
  return { ...cleaning(), supplier_name: "Example Supplier Ltd", supplier_tax_id: "GB 000 0000 09", invoice_number: fileName };
}

export function pending(id: string, fileName: string, createdAt: string): InvoiceDetail {
  return {
    id,
    file_name: fileName,
    created_at: createdAt,
    status: "pending",
    data: null,
    flags: [],
    corrections: [],
    failure: null,
    decision: null,
    pdf_url: null,
  };
}

function sample(number: number, hours: number, changes: Partial<InvoiceDetail>): InvoiceDetail {
  const id = `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;
  return { ...pending(id, `invoice-${number}.pdf`, hoursAgo(hours)), ...changes };
}

function hoursAgo(hours: number): string {
  return new Date(Date.now() - hours * HOUR).toISOString();
}

function office(number: string, minorUnits: number): InvoiceData {
  return {
    supplier_name: "Suministros Puente Imaginario S.L.",
    supplier_tax_id: "ES-B00000000",
    invoice_number: number,
    issue_date: "2026-06-15",
    total: { minor_units: minorUnits, currency: "EUR" },
    bank_account: OLD_ACCOUNT,
  };
}

function cleaning(): InvoiceData {
  return {
    supplier_name: "Pretend Cleaning Services Ltd",
    supplier_tax_id: "GB 000 0000 04",
    invoice_number: "7781",
    issue_date: "2026-03-07",
    total: { minor_units: 54_000, currency: "GBP" },
    bank_account: null,
  };
}
