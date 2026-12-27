import type { InvoiceData, InvoiceDetail } from "../api/api.ts";
import { formatDate, formatMoment, formatMoney } from "../texts/format.ts";
import { type Language, useLanguage } from "../texts/language.tsx";

const FIELDS = ["supplier_name", "supplier_tax_id", "invoice_number", "issue_date", "total", "bank_account"] as const;

type Field = (typeof FIELDS)[number];
type Corrections = InvoiceDetail["corrections"];

/** Marks each corrected field with what the model read and who changed it. */
export function Fields({ data, corrections }: { data: InvoiceData; corrections: Corrections }) {
  const { language, texts } = useLanguage();

  function mark(field: Field): string | undefined {
    const text = (data: InvoiceData) => show(language, data, field) ?? texts.review.noAccount;
    const read = corrections[0]?.before;
    const last = corrections.findLast(({ before, after }) => text(before) !== text(after));
    if (!read || !last || text(read) === text(data)) {
      return undefined;
    }
    return texts.correction.mark(text(read), last.analyst, formatMoment(language, last.corrected_at));
  }

  return (
    <dl>
      {FIELDS.map((field) => (
        <div key={field}>
          <dt>{texts.field[field]}</dt>
          <dd>
            {show(language, data, field) ?? texts.review.noAccount}
            {mark(field) && <p className="mark">{mark(field)}</p>}
          </dd>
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
function show(language: Language, data: InvoiceData, field: Field): string | null | undefined {
  switch (field) {
    case "total":
      return formatMoney(language, data.total);
    case "issue_date":
      return formatDate(language, data.issue_date);
    default:
      return data[field];
  }
}
