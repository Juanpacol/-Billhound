import { useState } from "react";
import type { Api, InvoiceStatus } from "./api/api.ts";
import { InvoiceList } from "./list/invoice-list.tsx";
import { Review } from "./review/review.tsx";
import { useOpenInvoice } from "./route.ts";
import { LanguageSwitch } from "./texts/language.tsx";
import { Upload } from "./upload/upload.tsx";

export function App({ api }: { api: Api }) {
  const openInvoice = useOpenInvoice();
  const [uploads, setUploads] = useState(0);
  // It lives here, so the filter is the same after reviewing an invoice.
  const [status, setStatus] = useState<InvoiceStatus>();

  function showUploaded() {
    setStatus(undefined);
    setUploads((count) => count + 1);
  }

  return (
    <>
      <header>
        <h1>Billhound</h1>
        <LanguageSwitch />
      </header>
      <main>
        {openInvoice ? (
          <Review key={openInvoice} api={api} id={openInvoice} />
        ) : (
          <>
            <Upload api={api} onUploaded={showUploaded} />
            {/* The key loads the list again after an upload. */}
            <InvoiceList key={uploads} api={api} status={status} onFilter={setStatus} />
          </>
        )}
      </main>
    </>
  );
}
