import { useSyncExternalStore } from "react";

/** The address keeps the open invoice, so the back button and shared links work. */
export function invoiceLink(id: string): string {
  return `#/invoices/${id}`;
}

export const LIST_LINK = "#/";

/** The invoice in the address, or nothing for the list. */
export function useOpenInvoice(): string | undefined {
  const hash = useSyncExternalStore(subscribe, () => location.hash);
  return /^#\/invoices\/([\w-]+)$/.exec(hash)?.[1];
}

function subscribe(onChange: () => void) {
  addEventListener("hashchange", onChange);
  return () => removeEventListener("hashchange", onChange);
}
