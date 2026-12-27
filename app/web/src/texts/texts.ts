import type { ErrorCode, Flag, InvoiceStatus } from "../api/api.ts";

/** Every text of the app. A language that misses one does not compile. */
export interface Texts {
  language: string;
  loading: string;
  status: Record<InvoiceStatus, string>;
  flag: Record<Flag["type"], string>;
  error: Record<ErrorCode, string>;
}
