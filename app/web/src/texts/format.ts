import type { InvoiceData } from "../api/api.ts";
import type { Language } from "./language.tsx";

/** The amount arrives in hundredths. */
export function formatMoney(language: Language, { minor_units, currency }: InvoiceData["total"]): string {
  return new Intl.NumberFormat(language, {
    style: "currency",
    currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
    // Spanish writes 1234,56 without this.
    useGrouping: "always",
  }).format(minor_units / 100);
}

/** A date of an invoice, like 2026-06-15. It is the same day in every time zone. */
export function formatDate(language: Language, date: string): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeZone: "UTC" }).format(new Date(date));
}

/** A moment, like a decision, in the time zone of the person. */
export function formatMoment(language: Language, moment: string): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(new Date(moment));
}
