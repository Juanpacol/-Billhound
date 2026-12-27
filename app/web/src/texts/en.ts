import type { Texts } from "./texts.ts";

export const en: Texts = {
  language: "Language",
  loading: "Loading",
  status: {
    pending: "Reading",
    in_review: "To review",
    failed: "Failed",
    approved: "Approved",
    rejected: "Rejected",
  },
  flag: {
    duplicate: "Possible duplicate",
    bank_account_change: "Bank account changed",
    unusual_amount: "Unusual amount",
  },
  error: {
    invalid_request: "Some data is not valid. Check it and try again.",
    unauthorized: "Your session ended. Log in again.",
    not_found: "This invoice does not exist.",
    wrong_status: "The status of this invoice does not allow that.",
    conflict: "Someone else changed this invoice. Review it again.",
    unavailable: "The service is not available. Try again in a moment.",
  },
};
