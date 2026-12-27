import { afterEach, expect, test, vi } from "vitest";
import { httpApi } from "./http.ts";

afterEach(() => vi.unstubAllGlobals());

function answer(status: number, body: unknown) {
  const fetch = vi.fn(async (_url: string, _init?: RequestInit) => Response.json(body, { status }));
  vi.stubGlobal("fetch", fetch);
  return fetch;
}

const api = httpApi("https://api.test/");

test("it calls the routes of the contract", async () => {
  const fetch = answer(200, { invoices: [] });
  expect(await api.listInvoices("in_review")).toEqual([]);
  expect(fetch).toHaveBeenCalledWith("https://api.test/invoices?status=in_review", { headers: {} });

  await api.createInvoice("new.pdf");
  expect(fetch).toHaveBeenLastCalledWith(
    "https://api.test/invoices",
    expect.objectContaining({ method: "POST", body: '{"file_name":"new.pdf"}' }),
  );
});

test("calls carry the token of the session, and the PDF does not", async () => {
  const session = { token: async () => "token-1", end: vi.fn(async () => {}) };
  const fetch = answer(200, { invoices: [] });
  const api = httpApi("https://api.test", session);
  await api.listInvoices();
  await api.createInvoice("new.pdf");
  await api.uploadPdf("https://storage.test/file", new Blob(["%PDF"]));

  const headers = fetch.mock.calls.map(([, init]) => init?.headers);
  expect(headers).toEqual([
    { authorization: "Bearer token-1" },
    { authorization: "Bearer token-1", "content-type": "application/json" },
    { "content-type": "application/pdf" },
  ]);
  expect(session.end).not.toHaveBeenCalled();
});

test("without a token it calls nothing and ends the session", async () => {
  const session = { token: async () => undefined, end: vi.fn(async () => {}) };
  const fetch = answer(200, {});
  await expect(httpApi("https://api.test", session).getInvoice("1")).rejects.toMatchObject({ code: "unauthorized" });
  expect(fetch).not.toHaveBeenCalled();
  expect(session.end).toHaveBeenCalledOnce();
});

test("only an unauthorized answer ends the session", async () => {
  const session = { token: async () => "token-1", end: vi.fn(async () => {}) };
  const api = httpApi("https://api.test", session);
  answer(503, { code: "unavailable" });
  await expect(api.getInvoice("1")).rejects.toMatchObject({ code: "unavailable" });
  expect(session.end).not.toHaveBeenCalled();
  answer(401, { message: "Unauthorized" });
  await expect(api.getInvoice("1")).rejects.toMatchObject({ code: "unauthorized" });
  expect(session.end).toHaveBeenCalledOnce();
});

test("the PDF goes straight to its link", async () => {
  const fetch = vi.fn(async (_url: string, _init?: RequestInit) => new Response());
  vi.stubGlobal("fetch", fetch);
  const pdf = new Blob(["%PDF"]);
  await api.uploadPdf("https://storage.test/file?signature=1", pdf);
  expect(fetch).toHaveBeenCalledWith("https://storage.test/file?signature=1", {
    method: "PUT",
    headers: { "content-type": "application/pdf" },
    body: pdf,
  });
});

test.each([
  [409, { code: "conflict" }, "conflict"],
  // API Gateway sends these without a code.
  [401, { message: "Unauthorized" }, "unauthorized"],
  [429, { message: "Too Many Requests" }, "unavailable"],
  [500, { code: "something new" }, "unavailable"],
])("an answer %i with %j is the error %s", async (status, body, code) => {
  answer(status, body);
  await expect(api.getInvoice("1")).rejects.toMatchObject({ code });
});

test("no connection is an unavailable error", async () => {
  vi.stubGlobal("fetch", () => Promise.reject(new TypeError("Failed to fetch")));
  await expect(api.getInvoice("1")).rejects.toMatchObject({ code: "unavailable" });
});
