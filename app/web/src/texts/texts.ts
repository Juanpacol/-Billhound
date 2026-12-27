import type { DuplicateReason, ErrorCode, FailureReason, Flag, InvoiceData, InvoiceStatus, Outcome } from "../api/api.ts";

/** Every text of the app. A language that misses one does not compile. */
export interface Texts {
  language: string;
  loading: string;
  retry: string;
  cancel: string;
  login: {
    title: string;
    intro: string;
    ended: string;
    failed: string;
    button: string;
    logOut: string;
  };
  upload: {
    title: string;
    choose: string;
    limits: string;
    notPdf: string;
    tooLarge: string;
    preview: string;
    send: string;
    sending: string;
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
  };
  review: {
    title: string;
    back: string;
    alreadyDecided: string;
    /** Goes before the list of changes. */
    changed: string;
    decided: Record<Outcome, (analyst: string, moment: string) => string>;
    pending: string;
    failure: Record<FailureReason, string>;
    uploadAgain: string;
    flags: string;
    noFlags: string;
    data: string;
    noAccount: string;
    pdf: string;
    noPdf: string;
  };
  field: Record<keyof InvoiceData | "currency", string>;
  /** Why an invoice has a flag. */
  reason: Record<DuplicateReason, string> & {
    seeOther: string;
    previousAccount: (account: string) => string;
    median: (amount: string) => string;
  };
  correction: {
    edit: string;
    save: string;
    saved: string;
    required: string;
    invalid: Record<"total" | "currency", string>;
    /** What the model read, and who corrected it. */
    mark: (read: string, analyst: string, moment: string) => string;
  };
  decision: {
    approve: string;
    reject: string;
    confirm: Record<Outcome, string>;
    note: string;
    yes: Record<Outcome, string>;
  };
  status: Record<InvoiceStatus, string>;
  flag: Record<Flag["type"], string>;
  error: Record<ErrorCode, string>;
}
