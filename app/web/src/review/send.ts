import { useState } from "react";
import { ApiError, type ErrorCode, type InvoiceData, type InvoiceDetail } from "../api/api.ts";

/** Someone else decided or changed the invoice first. */
export type OutdatedCode = "wrong_status" | "conflict";

/** What the forms of an open invoice share. */
export interface FormProps {
  id: string;
  /** The data on the screen. The API saves nothing if it is outdated. */
  seen: InvoiceData;
  onSaved: (invoice: InvoiceDetail) => void;
  onOutdated: (code: OutdatedCode, seen: InvoiceData) => Promise<void>;
}

/** Saves a decision or a correction. */
export function useSend({ seen, onSaved, onOutdated }: FormProps) {
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<ErrorCode>();

  /** Returns true when the page has the current invoice, so the form can close. */
  async function send(action: () => Promise<InvoiceDetail>): Promise<boolean> {
    setSending(true);
    setError(undefined);
    try {
      onSaved(await action());
      return true;
    } catch (error) {
      return await explain(error instanceof ApiError ? error.code : "unavailable");
    } finally {
      setSending(false);
    }
  }

  async function explain(code: ErrorCode): Promise<boolean> {
    if (code === "wrong_status" || code === "conflict") {
      try {
        await onOutdated(code, seen);
        return true;
      } catch {
        // The current invoice did not load, so the form shows the error.
      }
    }
    setError(code);
    return false;
  }

  return { send, sending, error };
}
