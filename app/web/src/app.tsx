import type { Api } from "./api/api.ts";
import { InvoiceList } from "./list/invoice-list.tsx";
import { LanguageSwitch } from "./texts/language.tsx";

export function App({ api }: { api: Api }) {
  return (
    <>
      <header>
        <h1>Billhound</h1>
        <LanguageSwitch />
      </header>
      <main>
        <InvoiceList api={api} />
      </main>
    </>
  );
}
