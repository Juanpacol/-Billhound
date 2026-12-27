import { type FormEvent, useState } from "react";
import type { Api, Outcome } from "../api/api.ts";
import { useLanguage } from "../texts/language.tsx";
import { type FormProps, useSend } from "./send.ts";

// The API has the same limit.
const MAX_NOTE = 1000;

export function DecisionForm({ api, ...props }: FormProps & { api: Api }) {
  const { id, seen } = props;
  const { texts } = useLanguage();
  const [outcome, setOutcome] = useState<Outcome>();
  const [note, setNote] = useState("");
  const { send, sending, error } = useSend(props);

  async function decide(event: FormEvent, outcome: Outcome) {
    event.preventDefault();
    // If the invoice was outdated, the analyst decides again. The note stays.
    if (await send(() => api.decideInvoice(id, { outcome, seen, note }))) {
      setOutcome(undefined);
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
    <form className="notice" onSubmit={(event) => decide(event, outcome)}>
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
