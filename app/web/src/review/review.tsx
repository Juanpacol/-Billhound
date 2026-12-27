import { useEffect, useRef, useState } from "react";
import { type Api, ApiError, type ErrorCode, type InvoiceData, type InvoiceDetail } from "../api/api.ts";
import { ErrorMessage } from "../error-message.tsx";
import { LIST_LINK } from "../route.ts";
import { formatMoment } from "../texts/format.ts";
import { useLanguage } from "../texts/language.tsx";
import { CorrectionForm } from "./correction-form.tsx";
import { DecisionForm } from "./decision-form.tsx";
import { Changes, Fields } from "./fields.tsx";
import { FlagReason } from "./flag-reason.tsx";
import type { FormProps, OutdatedCode } from "./send.ts";

/** One invoice, with what the analyst needs to decide. */
export function Review({ api, id }: { api: Api; id: string }) {
  const { texts } = useLanguage();
  const [invoice, setInvoice] = useState<InvoiceDetail>();
  const [error, setError] = useState<ErrorCode>();
  const [attempt, setAttempt] = useState(0);
  const title = useRef<HTMLHeadingElement>(null);

  // Tells screen readers that the page changed, and goes to the top.
  useEffect(() => title.current?.focus(), []);

  useEffect(() => {
    let active = true;
    api.getInvoice(id).then(
      (found) => active && setInvoice(found),
      (error) => active && setError(error instanceof ApiError ? error.code : "unavailable"),
    );
    return () => {
      active = false;
    };
  }, [api, id, attempt]);

  function retry() {
    setError(undefined);
    setAttempt(attempt + 1);
  }

  return (
    <section aria-labelledby="review">
      <a href={LIST_LINK}>{texts.review.back}</a>
      <h2 id="review" ref={title} tabIndex={-1}>
        {texts.review.title}
      </h2>
      {error && <ErrorMessage code={error} onRetry={retry} />}
      {!error && !invoice && <p role="status">{texts.loading}</p>}
      {invoice && <Invoice api={api} invoice={invoice} onChange={setInvoice} />}
    </section>
  );
}

interface InvoiceProps {
  api: Api;
  invoice: InvoiceDetail;
  onChange: (invoice: InvoiceDetail) => void;
}

function Invoice({ api, invoice, onChange }: InvoiceProps) {
  const { language, texts } = useLanguage();
  /** Why nothing was saved, with the data that was on the screen. */
  const [outdated, setOutdated] = useState<{ code: OutdatedCode; seen: InvoiceData }>();
  const [editing, setEditing] = useState(false);
  const [corrected, setCorrected] = useState(false);
  const { corrections, data, decision, failure, flags, status } = invoice;

  /** Someone else changed the invoice first, so the page shows the current one. */
  async function reload(code: OutdatedCode, seen: InvoiceData) {
    onChange(await api.getInvoice(invoice.id));
    setOutdated({ code, seen });
    setCorrected(false);
  }

  function saved(invoice: InvoiceDetail) {
    setOutdated(undefined);
    // Only a correction leaves the invoice in review.
    setCorrected(invoice.status === "in_review");
    onChange(invoice);
  }

  const form: FormProps | undefined =
    status === "in_review" && data ? { id: invoice.id, seen: data, onSaved: saved, onOutdated: reload } : undefined;

  return (
    <div className="review">
      <div>
        <p className="file-name">{invoice.file_name}</p>
        <p>
          <span className={`badge ${status}`}>{texts.status[status]}</span>
        </p>

        {outdated?.code === "wrong_status" && <p role="alert">{texts.review.alreadyDecided}</p>}
        {outdated?.code === "conflict" && data && (
          <div role="alert" className="notice">
            <p>{texts.review.changed}</p>
            <Changes before={outdated.seen} after={data} />
          </div>
        )}
        {decision && (
          <div className="notice" role="status">
            <p>{texts.review.decided[decision.outcome](decision.analyst, formatMoment(language, decision.decided_at))}</p>
            {decision.note && <p className="note">{decision.note}</p>}
          </div>
        )}
        {status === "pending" && <p>{texts.review.pending}</p>}
        {failure && (
          <p className="notice">
            {texts.review.failure[failure]} {texts.review.uploadAgain}
          </p>
        )}

        {data && (
          <>
            {corrected && (
              <p className="notice" role="status">
                {texts.correction.saved}
              </p>
            )}
            <h3>{texts.review.flags}</h3>
            {flags.length === 0 && <p>{texts.review.noFlags}</p>}
            <ul className="reasons">
              {flags.map((flag, index) => (
                <li key={index}>
                  <FlagReason flag={flag} />
                </li>
              ))}
            </ul>
            <h3>{texts.review.data}</h3>
            {form && editing ? (
              <CorrectionForm api={api} {...form} onClose={() => setEditing(false)} />
            ) : (
              <Fields data={data} corrections={corrections} />
            )}
          </>
        )}
        {/* Nobody decides while there are changes that are not saved. */}
        {form && !editing && (
          <>
            <button type="button" className="edit" onClick={() => setEditing(true)}>
              {texts.correction.edit}
            </button>
            <DecisionForm api={api} {...form} />
          </>
        )}
      </div>
      {status !== "pending" && <Pdf url={invoice.pdf_url} />}
    </div>
  );
}

/** Keeps the first link, because a new one would load the same PDF again. */
function Pdf({ url }: { url?: string | null }) {
  const { texts } = useLanguage();
  const [first] = useState(url);
  // Hides the page thumbnails, so the page is larger.
  return first ? <iframe src={`${first}#navpanes=0`} title={texts.review.pdf} /> : <p className="empty">{texts.review.noPdf}</p>;
}
