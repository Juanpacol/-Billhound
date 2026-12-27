import { useState } from "react";
import type { Api } from "./api/api.ts";
import { InvoiceList } from "./list/invoice-list.tsx";
import { LanguageSwitch } from "./texts/language.tsx";
import { Upload } from "./upload/upload.tsx";

export function App({ api }: { api: Api }) {
  const [uploads, setUploads] = useState(0);

  return (
    <>
      <header>
        <h1>Billhound</h1>
        <LanguageSwitch />
      </header>
      <main>
        <Upload api={api} onUploaded={() => setUploads((count) => count + 1)} />
        {/* The key loads the list again without a filter, so the new invoice is there. */}
        <InvoiceList key={uploads} api={api} />
      </main>
    </>
  );
}
