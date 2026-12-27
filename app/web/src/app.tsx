import { useEffect, useState } from "react";
import type { Api, InvoiceSummary } from "./api/api.ts";

/** Shows that the API works. The real invoice list replaces it. */
export function App({ api }: { api: Api }) {
  const [invoices, setInvoices] = useState<InvoiceSummary[]>();
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    api.listInvoices().then(setInvoices, () => setFailed(true));
  }, [api]);

  return (
    <main>
      <h1>Billhound</h1>
      {failed && <p role="alert">The invoices could not be loaded.</p>}
      {!failed && !invoices && <p>Loading</p>}
      <ul>
        {invoices?.map((invoice) => (
          <li key={invoice.id}>
            {invoice.supplier_name ?? invoice.file_name}: {invoice.status}
            {invoice.flags.map((flag) => `, ${flag.type}`)}
          </li>
        ))}
      </ul>
    </main>
  );
}
