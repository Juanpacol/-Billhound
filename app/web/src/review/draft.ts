import type { InvoiceData } from "../api/api.ts";
import type { Language } from "../texts/language.tsx";

export const DRAFT_FIELDS = [
  "supplier_name",
  "supplier_tax_id",
  "invoice_number",
  "issue_date",
  "total",
  "currency",
  "bank_account",
] as const;
export type DraftField = (typeof DRAFT_FIELDS)[number];

/** The data as the person writes it. */
export type Draft = Record<DraftField, string>;

export function toDraft(language: Language, data: InvoiceData): Draft {
  const digits = String(data.total.minor_units).padStart(3, "0");
  const point = language === "es" ? "," : ".";
  return {
    supplier_name: data.supplier_name,
    supplier_tax_id: data.supplier_tax_id,
    invoice_number: data.invoice_number,
    issue_date: data.issue_date,
    total: `${digits.slice(0, -2)}${point}${digits.slice(-2)}`,
    currency: data.total.currency,
    bank_account: data.bank_account ?? "",
  };
}

/** Uses the same rules as the API. Only the bank account can be empty. */
export function invalidFields(draft: Draft): DraftField[] {
  const valid: Record<DraftField, boolean> = {
    supplier_name: draft.supplier_name.trim() !== "",
    supplier_tax_id: hasText(draft.supplier_tax_id),
    invoice_number: hasText(draft.invoice_number),
    issue_date: /^\d{4}-\d{2}-\d{2}$/.test(draft.issue_date),
    total: hundredths(draft.total) > 0,
    currency: /^[a-z]{3}$/i.test(draft.currency.trim()),
    bank_account: true,
  };
  return DRAFT_FIELDS.filter((field) => !valid[field]);
}

/** Only for a draft without invalid fields. */
export function toData(draft: Draft): InvoiceData {
  return {
    supplier_name: draft.supplier_name.trim(),
    supplier_tax_id: draft.supplier_tax_id.trim(),
    invoice_number: draft.invoice_number.trim(),
    issue_date: draft.issue_date,
    total: { minor_units: hundredths(draft.total), currency: draft.currency.trim().toUpperCase() },
    bank_account: hasText(draft.bank_account) ? draft.bank_account.trim() : null,
  };
}

function hasText(text: string): boolean {
  return /[\p{L}\p{N}]/u.test(text);
}

/**
 * Turns 1234,56 or 1234.56 into 123456, and anything else into 0. It rejects
 * 1.234, because that can be one thousand or one with decimals.
 */
function hundredths(text: string): number {
  const [, units, decimals = ""] = /^(\d{1,12})(?:[.,](\d{1,2}))?$/.exec(text.trim()) ?? [];
  return units ? Number(units + decimals.padEnd(2, "0")) : 0;
}
