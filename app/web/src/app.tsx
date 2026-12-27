import { useEffect, useState } from "react";
import { type Api, ApiError, type ErrorCode, type InvoiceSummary } from "./api/api.ts";
import { formatMoment, formatMoney } from "./texts/format.ts";
import { LanguageSwitch, useLanguage } from "./texts/language.tsx";

/** Shows that the API and the texts work. The real invoice list replaces it. */
export function App({ api }: { api: Api }) {
  const { language, texts } = useLanguage();
  const [invoices, setInvoices] = useState<InvoiceSummary[]>();
  const [error, setError] = useState<ErrorCode>();

  useEffect(() => {
    api.listInvoices().then(setInvoices, (error) => {
      setError(error instanceof ApiError ? error.code : "unavailable");
    });
  }, [api]);

  return (
    <main>
      <h1>Billhound</h1>
      <LanguageSwitch />
      {error && <p role="alert">{texts.error[error]}</p>}
      {!error && !invoices && <p>{texts.loading}</p>}
      <ul>
        {invoices?.map((invoice) => (
          <li key={invoice.id}>
            {[
              invoice.supplier_name ?? invoice.file_name,
              formatMoment(language, invoice.created_at),
              invoice.total && formatMoney(language, invoice.total),
              texts.status[invoice.status],
              ...invoice.flags.map((flag) => texts.flag[flag.type]),
            ]
              .filter(Boolean)
              .join(" | ")}
          </li>
        ))}
      </ul>
    </main>
  );
}
