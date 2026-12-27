// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { ApiError } from "./api/api.ts";
import { fakeApi } from "./api/fake.ts";
import { App } from "./app.tsx";
import { LanguageProvider } from "./texts/language.tsx";

beforeEach(() => localStorage.clear());
afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

function open(browserLanguages: string[], api = fakeApi()) {
  vi.spyOn(navigator, "languages", "get").mockReturnValue(browserLanguages);
  render(
    <LanguageProvider>
      <App api={api} />
    </LanguageProvider>,
  );
}

test.each([
  [["es-CO", "en"], "Idioma"],
  [["en-GB", "es"], "Language"],
  [["fr-FR", "es"], "Idioma"],
  [["fr-FR"], "Language"],
])("a browser in %j starts with the label %s", (languages, label) => {
  open(languages);
  expect(screen.getByLabelText(label)).toBeTruthy();
});

test("the switch changes the texts and the app remembers it", async () => {
  open(["en"]);
  expect(await screen.findByText(/Possible duplicate/)).toBeTruthy();

  await userEvent.selectOptions(screen.getByLabelText("Language"), "Español");
  expect(screen.getByText(/Posible duplicado/)).toBeTruthy();
  expect(screen.queryByText(/Possible duplicate/)).toBeNull();
  expect(document.documentElement.lang).toBe("es");

  cleanup();
  open(["en"]);
  expect(screen.getByLabelText("Idioma")).toBeTruthy();
});

test("an error is shown in the chosen language", async () => {
  const api = { ...fakeApi(), listInvoices: () => Promise.reject(new ApiError("unauthorized")) };
  open(["es"], api);
  expect((await screen.findByRole("alert")).textContent).toBe("Tu sesión terminó. Inicia sesión otra vez.");
});
