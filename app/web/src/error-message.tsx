import type { ErrorCode } from "./api/api.ts";
import { useLanguage } from "./texts/language.tsx";

export function ErrorMessage({ code, onRetry }: { code: ErrorCode; onRetry: () => void }) {
  const { texts } = useLanguage();
  return (
    <div className="error">
      <p role="alert">{texts.error[code]}</p>
      <button type="button" onClick={onRetry}>
        {texts.retry}
      </button>
    </div>
  );
}
