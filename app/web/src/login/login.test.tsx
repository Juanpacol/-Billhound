// @vitest-environment jsdom
import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { ErrorResponse, User } from "oidc-client-ts";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { LanguageProvider } from "../texts/language.tsx";
import { Login } from "./login.tsx";
import { createManager, createSession, logOut } from "./session.ts";

const settings = { authority: "https://pool.test", clientId: "client-1", domain: "https://login.test" };

beforeEach(() => localStorage.setItem("billhound-language", "es"));
afterEach(() => {
  cleanup();
  sessionStorage.clear();
  history.replaceState(null, "", "/");
});

function user(secondsLeft: number, access_token = "access-1", state?: string) {
  return new User({
    access_token,
    token_type: "Bearer",
    profile: { sub: "1", iss: settings.authority, aud: settings.clientId, exp: 0, iat: 0 },
    expires_at: Math.floor(Date.now() / 1000) + secondsLeft,
    userState: state,
  });
}

function open(manager = createManager(settings)) {
  render(
    <LanguageProvider>
      <Login manager={manager}>
        <p>Private</p>
      </Login>
    </LanguageProvider>,
  );
  return manager;
}

test("without a login the app is hidden, and the button opens Cognito in the language of the app", async () => {
  location.hash = "#/invoices/1";
  const manager = open();
  const redirect = vi.spyOn(manager, "signinRedirect").mockResolvedValue();
  await userEvent.click(await screen.findByRole("button", { name: "Iniciar sesión" }));
  expect(screen.queryByText("Private")).toBeNull();
  expect(redirect).toHaveBeenCalledWith({ state: "#/invoices/1", extraQueryParams: { lang: "es" } });
});

test("after the login it opens the page from before, without the code in the address", async () => {
  history.replaceState(null, "", "/?code=abc&state=xyz");
  const manager = createManager(settings);
  vi.spyOn(manager, "signinCallback").mockResolvedValue(user(3600, "access-1", "#/invoices/1"));
  open(manager);
  expect(await screen.findByText("Private")).toBeTruthy();
  expect(location.href).toBe(`${location.origin}/#/invoices/1`);
});

test("a failed login says so and lets the person try again", async () => {
  history.replaceState(null, "", "/?error=access_denied&state=xyz");
  open();
  expect((await screen.findByRole("alert")).textContent).toBe("No se pudo iniciar sesión. Intenta de nuevo.");
  expect(screen.getByRole("button", { name: "Iniciar sesión" })).toBeTruthy();
});

test("when the session ends, the app asks to log in again", async () => {
  const manager = createManager(settings);
  await manager.storeUser(user(3600));
  open(manager);
  expect(await screen.findByText("Private")).toBeTruthy();
  await act(() => createSession(manager).end());
  expect(screen.queryByText("Private")).toBeNull();
  expect(screen.getByText(/^Tu sesión terminó/)).toBeTruthy();
});

test("the session gives the access token and renews an old one", async () => {
  const manager = createManager(settings);
  const session = createSession(manager);
  expect(await session.token()).toBeUndefined();

  const renew = vi.spyOn(manager, "signinSilent").mockResolvedValue(user(3600, "access-2"));
  await manager.storeUser(user(3600));
  expect(await session.token()).toBe("access-1");
  expect(renew).not.toHaveBeenCalled();

  await manager.storeUser(user(-10));
  expect(await session.token()).toBe("access-2");
});

test("only Cognito can end the session when the token is old", async () => {
  const manager = createManager(settings);
  await manager.storeUser(user(-10));
  const renew = vi.spyOn(manager, "signinSilent").mockRejectedValueOnce(new TypeError("Failed to fetch"));
  await expect(createSession(manager).token()).rejects.toMatchObject({ code: "unavailable" });
  renew.mockRejectedValueOnce(new ErrorResponse({ error: "invalid_grant" }));
  expect(await createSession(manager).token()).toBeUndefined();
});

test("log out removes the token and closes the session in Cognito", async () => {
  const manager = createManager(settings);
  await manager.storeUser(user(3600));
  const go = vi.fn();
  await logOut(manager, settings, go);
  expect(await manager.getUser()).toBeNull();
  const url = new URL(go.mock.calls[0]![0]);
  expect(`${url.origin}${url.pathname}`).toBe("https://login.test/logout");
  expect(Object.fromEntries(url.searchParams)).toEqual({ client_id: "client-1", logout_uri: `${location.origin}/` });
});
