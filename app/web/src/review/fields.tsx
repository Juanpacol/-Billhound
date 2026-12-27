import type { InvoiceData } from "../api/api.ts";
import { formatDate, formatMoney } from "../texts/format.ts";
import { type Language, useLanguage } from "../texts/language.tsx";

const FIELDS = ["supplier_name", "supplier_tax_id", "invoice_number", "issue_date", "total", "bank_account"] as const;

export function Fields({ data }: { data: InvoiceData }) {
  const { language, texts } = useLanguage();
  return (
    <dl>
      {FIELDS.map((field) => (
        <div key={field}>
          <dt>{texts.field[field]}</dt>
          <dd>{show(language, data, field) ?? texts.review.noAccount}</dd>
        </div>
      ))}
    </dl>
  );
}

/** Only the fields that are different. */
export function Changes({ before, after }: { before: InvoiceData; after: InvoiceData }) {
  const { language, texts } = useLanguage();
  return (
    <ul>
      {FIELDS.map((field) => {
        const old = show(language, before, field) ?? texts.review.noAccount;
        const current = show(language, after, field) ?? texts.review.noAccount;
        return (
          old !== current && (
            <li key={field}>
              {texts.field[field]}: <del>{old}</del> <ins>{current}</ins>
            </li>
          )
        );
      })}
    </ul>
  );
}

/** Only the bank account can be missing. */
function show(language: Language, data: InvoiceData, field: (typeof FIELDS)[number]): string | null | undefined {
  switch (field) {
    case "total":
      return formatMoney(language, data.total);
    case "issue_date":
      return formatDate(language, data.issue_date);
    default:
      return data[field];
  }
}
