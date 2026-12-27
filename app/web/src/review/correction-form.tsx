import { type FormEvent, useRef, useState } from "react";
import type { Api } from "../api/api.ts";
import { useLanguage } from "../texts/language.tsx";
import { DRAFT_FIELDS, type DraftField, invalidFields, toData, toDraft } from "./draft.ts";
import { type FormProps, useSend } from "./send.ts";

interface Props extends FormProps {
  api: Api;
  onClose: () => void;
}

/** Lets the analyst write what the model read wrong. */
export function CorrectionForm({ api, onClose, ...props }: Props) {
  const { id, seen } = props;
  const { language, texts } = useLanguage();
  const [original] = useState(() => toDraft(language, seen));
  const [draft, setDraft] = useState(original);
  const [invalid, setInvalid] = useState<DraftField[]>([]);
  const { send, sending, error } = useSend(props);
  const form = useRef<HTMLFormElement>(null);

  async function save(event: FormEvent) {
    event.preventDefault();
    const wrong = invalidFields(draft);
    setInvalid(wrong);
    if (wrong[0]) {
      form.current?.querySelector<HTMLInputElement>(`[name="${wrong[0]}"]`)?.focus();
      return;
    }
    const unchanged = DRAFT_FIELDS.every((field) => draft[field].trim() === original[field]);
    if (unchanged || (await send(() => api.correctInvoice(id, seen, toData(draft))))) {
      onClose();
    }
  }

  return (
    // The app explains the errors, because the browser uses its own language.
    <form ref={form} className="correction" noValidate onSubmit={save}>
      {DRAFT_FIELDS.map((field, index) => {
        const wrong = invalid.includes(field);
        return (
          <div key={field}>
            <label htmlFor={field}>{texts.field[field]}</label>
            <input
              id={field}
              name={field}
              type={field === "issue_date" ? "date" : "text"}
              inputMode={field === "total" ? "decimal" : undefined}
              autoComplete="off"
              autoFocus={index === 0}
              value={draft[field]}
              aria-invalid={wrong}
              aria-describedby={wrong ? `${field}-error` : undefined}
              onChange={(event) => setDraft({ ...draft, [field]: event.target.value })}
            />
            {wrong && (
              <p id={`${field}-error`} className="wrong">
                {field === "total" || field === "currency" ? texts.correction.invalid[field] : texts.correction.required}
              </p>
            )}
          </div>
        );
      })}
      {error && <p role="alert">{texts.error[error]}</p>}
      <div className="actions">
        <button type="submit" className="main" disabled={sending}>
          {texts.correction.save}
        </button>
        <button type="button" disabled={sending} onClick={onClose}>
          {texts.cancel}
        </button>
      </div>
    </form>
  );
}
