import type { ErrorCode, Flag, InvoiceStatus } from "../api/api.ts";

/** Every text of the app. A language that misses one does not compile. */
export interface Texts {
  language: string;
  loading: string;
  upload: {
    title: string;
    choose: string;
    limits: string;
    notPdf: string;
    tooLarge: string;
    preview: string;
    send: string;
    sending: string;
    cancel: string;
    sent: string;
    failed: string;
  };
  list: {
    title: string;
    filter: string;
    all: string;
    supplier: string;
    number: string;
    total: string;
    status: string;
    flags: string;
    late: string;
    empty: string;
    noneWithStatus: string;
    retry: string;
  };
  status: Record<InvoiceStatus, string>;
  flag: Record<Flag["type"], string>;
  error: Record<ErrorCode, string>;
}
