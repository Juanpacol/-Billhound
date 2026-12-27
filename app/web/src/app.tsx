import { useState } from "react";
import type { Api, InvoiceStatus } from "./api/api.ts";
import { Header } from "./header.tsx";
import { InvoiceList } from "./list/invoice-list.tsx";
import { Review } from "./review/review.tsx";
import { useOpenInvoice } from "./route.ts";
import { Upload } from "./upload/upload.tsx";

/** Without `onLogOut` there is no login. */
export function App({ api, onLogOut }: { api: Api; onLogOut?: () => void }) {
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
      <Header onLogOut={onLogOut} />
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
