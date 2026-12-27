import { LanguageSwitch, useLanguage } from "./texts/language.tsx";

export function Header({ onLogOut }: { onLogOut?: () => void }) {
  const { texts } = useLanguage();
  return (
    <header>
      <h1>Billhound</h1>
      <div className="options">
        <LanguageSwitch />
        {onLogOut && (
          <button type="button" onClick={onLogOut}>
            {texts.login.logOut}
          </button>
        )}
      </div>
    </header>
  );
}
