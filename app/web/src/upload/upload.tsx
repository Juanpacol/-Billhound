import { type ChangeEvent, useEffect, useState } from "react";
import { type Api, ApiError, type ErrorCode } from "../api/api.ts";
import { useLanguage } from "../texts/language.tsx";

// The API has the same limits.
const MAX_BYTES = 10 * 1024 * 1024;
const MAX_FILE_NAME = 200;

export function Upload({ api, onUploaded }: { api: Api; onUploaded: () => void }) {
  const { texts } = useLanguage();
  const [file, setFile] = useState<File>();
  const [notice, setNotice] = useState<"notPdf" | "tooLarge" | "sent">();

  function choose(event: ChangeEvent<HTMLInputElement>) {
    const chosen = event.target.files?.[0];
    if (!chosen) {
      return;
    }
    // Without this, choosing the same file again does nothing.
    event.target.value = "";
    if (chosen.type !== "application/pdf") {
      setNotice("notPdf");
    } else if (chosen.size > MAX_BYTES) {
      setNotice("tooLarge");
    } else {
      setNotice(undefined);
      setFile(chosen);
    }
  }

  function finish() {
    setFile(undefined);
    setNotice("sent");
    onUploaded();
  }

  return (
    <section className="upload" aria-labelledby="upload">
      <h2 id="upload">{texts.upload.title}</h2>
      {file ? (
        <Preview api={api} file={file} onSent={finish} onCancel={() => setFile(undefined)} />
      ) : (
        <>
          <label className="choose">
            <input type="file" accept="application/pdf" aria-describedby="limits" onChange={choose} />
            <span>{texts.upload.choose}</span>
          </label>
          <p id="limits" className="limits">
            {texts.upload.limits}
          </p>
          {notice && <p role={notice === "sent" ? "status" : "alert"}>{texts.upload[notice]}</p>}
        </>
      )}
    </section>
  );
}

interface PreviewProps {
  api: Api;
  file: File;
  onSent: () => void;
  onCancel: () => void;
}

/** Shows the PDF, so the person can see that it is the right file. */
function Preview({ api, file, onSent, onCancel }: PreviewProps) {
  const { texts } = useLanguage();
  const [url, setUrl] = useState<string>();
  const [sending, setSending] = useState(false);
  const [error, setError] = useState<ErrorCode>();

  useEffect(() => {
    const url = URL.createObjectURL(file);
    setUrl(url);
    return () => URL.revokeObjectURL(url);
  }, [file]);

  /** Every try creates a new invoice. */
  async function send() {
    setSending(true);
    setError(undefined);
    try {
      const { upload_url } = await api.createInvoice([...file.name].slice(0, MAX_FILE_NAME).join(""));
      await api.uploadPdf(upload_url, file);
    } catch (error) {
      setError(error instanceof ApiError ? error.code : "unavailable");
      setSending(false);
      return;
    }
    onSent();
  }

  return (
    <>
      <p className="file-name">{file.name}</p>
      {url && <iframe src={url} title={texts.upload.preview} />}
      {error && (
        <p role="alert">
          {texts.upload.failed} {texts.error[error]}
        </p>
      )}
      <div className="actions">
        <button type="button" className="main" disabled={sending} onClick={send}>
          {sending ? texts.upload.sending : texts.upload.send}
        </button>
        <button type="button" disabled={sending} onClick={onCancel}>
          {texts.upload.cancel}
        </button>
      </div>
    </>
  );
}
