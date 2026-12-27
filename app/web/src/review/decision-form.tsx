import { type FormEvent, useState } from "react";
import { type Api, ApiError, type ErrorCode, type InvoiceData, type InvoiceDetail, type Outcome } from "../api/api.ts";
import { useLanguage } from "../texts/language.tsx";

// The API has the same limit.
const MAX_NOTE = 1000;

interface Props {
  api: Api;
  id: string;
  /** The data on the screen. The API rejects the decision if it is outdated. */
  seen: InvoiceData;
  onDecided: (invoice: InvoiceDetail) => void;
  onOutdated: (code: "wrong_status" | "conflict", seen: InvoiceData) => Promise<void>;
}

export function DecisionForm({ api, id, seen, onDecided, onOutdated }: Props) {
  const { texts } = useLanguage();
  const [outcome, setOutcome] = useState<Outcome>();
  const [note, setNote] = useState("");
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<ErrorCode>();

  async function send(event: FormEvent, outcome: Outcome) {
    event.preventDefault();
    setSending(true);
    setError(undefined);
    try {
      onDecided(await api.decideInvoice(id, { outcome, seen, note }));
    } catch (error) {
      await explain(error);
    }
    setSending(false);
  }

  async function explain(error: unknown) {
    const code = error instanceof ApiError ? error.code : "unavailable";
    if (code !== "wrong_status" && code !== "conflict") {
      setError(code);
      return;
    }
    try {
      await onOutdated(code, seen);
      // The analyst decides again with the new data. The note stays.
      setOutcome(undefined);
    } catch {
      setError(code);
    }
  }

  if (!outcome) {
    return (
      <div className="actions">
        <button type="button" className="main" onClick={() => setOutcome("approved")}>
          {texts.decision.approve}
        </button>
        <button type="button" onClick={() => setOutcome("rejected")}>
          {texts.decision.reject}
        </button>
      </div>
    );
  }

  return (
    <form className="notice" onSubmit={(event) => send(event, outcome)}>
      <p>{texts.decision.confirm[outcome]}</p>
      <label>
        {texts.decision.note}
        <textarea autoFocus rows={3} maxLength={MAX_NOTE} value={note} onChange={(event) => setNote(event.target.value)} />
      </label>
      {error && <p role="alert">{texts.error[error]}</p>}
      <div className="actions">
        <button type="submit" className="main" disabled={sending}>
          {texts.decision.yes[outcome]}
        </button>
        <button type="button" disabled={sending} onClick={() => setOutcome(undefined)}>
          {texts.cancel}
        </button>
      </div>
    </form>
  );
}
