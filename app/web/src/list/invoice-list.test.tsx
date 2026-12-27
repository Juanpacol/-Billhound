// @vitest-environment jsdom
import { act, cleanup, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { type Api, ApiError, type InvoiceStatus, type InvoiceSummary } from "../api/api.ts";
import { fakeApi } from "../api/fake.ts";
import { LanguageProvider } from "../texts/language.tsx";
import { InvoiceList } from "./invoice-list.tsx";

beforeEach(() => localStorage.setItem("billhound-language", "en"));
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

function List({ api }: { api: Api }) {
  const [status, setStatus] = useState<InvoiceStatus>();
  return <InvoiceList api={api} status={status} onFilter={setStatus} />;
}

function open(listInvoices: Api["listInvoices"] = fakeApi().listInvoices) {
  render(
    <LanguageProvider>
      <List api={{ ...fakeApi(), listInvoices }} />
    </LanguageProvider>,
  );
}

function pending(minutes: number): InvoiceSummary {
  const created_at = new Date(Date.now() - minutes * 60_000).toISOString();
  return { id: "1", file_name: "new.pdf", created_at, status: "pending", flags: [] };
}

/** Lets the time pass and the answers of the API arrive. */
const wait = (time: number) => act(() => vi.advanceTimersByTimeAsync(time));

test("a row shows the supplier, number, total, status and flags", async () => {
  open();
  const row = (await screen.findByText("P2026/001")).closest("tr")!;
  const cells = within(row).getAllByRole("cell").map((cell) => cell.textContent);
  expect(cells).toEqual(["Suministros Puente Imaginario S.L.", "P2026/001", "€242.00", "To review", "Possible duplicate"]);
});

test("an invoice without a supplier shows its file name", async () => {
  open();
  expect(await screen.findByText("invoice-7.pdf")).toBeTruthy();
});

test("the filter shows only one status", async () => {
  open();
  await screen.findByRole("table");
  await userEvent.click(screen.getByRole("radio", { name: "Rejected" }));
  await screen.findByRole("table");
  expect(screen.getAllByRole("row")).toHaveLength(2);
  expect(screen.getByText("7702")).toBeTruthy();
});

test("a slow answer for an old filter is ignored", async () => {
  let answerAll = (_: InvoiceSummary[]) => {};
  open((status) => (status ? Promise.resolve([]) : new Promise((resolve) => (answerAll = resolve))));
  await userEvent.click(screen.getByRole("radio", { name: "Approved" }));
  await act(async () => answerAll([pending(1)]));
  expect(screen.queryByText("new.pdf")).toBeNull();
  expect(screen.getByText("No invoices have this status.")).toBeTruthy();
});

test("an empty list says that there are no invoices", async () => {
  open(async () => []);
  expect(screen.getByRole("status").textContent).toBe("Loading");
  expect(await screen.findByText("There are no invoices yet.")).toBeTruthy();
});

test("after an error the person can try again", async () => {
  const list = vi.fn<Api["listInvoices"]>().mockRejectedValueOnce(new ApiError("unavailable")).mockResolvedValue([pending(1)]);
  open(list);
  expect((await screen.findByRole("alert")).textContent).toBe("The service is not available. Try again in a moment.");
  await userEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByText("new.pdf")).toBeTruthy();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("the list refreshes until the invoice is read", async () => {
  vi.useFakeTimers();
  const read: InvoiceSummary = { ...pending(1), status: "in_review", supplier_name: "New Supplier" };
  const list = vi.fn<Api["listInvoices"]>().mockResolvedValueOnce([pending(1)]).mockResolvedValue([read]);
  open(list);
  await wait(0);
  expect(screen.getByText("new.pdf")).toBeTruthy();
  await wait(5_000);
  expect(screen.getByText("New Supplier")).toBeTruthy();
  await wait(60_000);
  expect(list).toHaveBeenCalledTimes(2);
});

test("an error in a refresh keeps the list on the screen", async () => {
  vi.useFakeTimers();
  open(vi.fn<Api["listInvoices"]>().mockResolvedValueOnce([pending(1)]).mockRejectedValue(new ApiError("unavailable")));
  await wait(5_000);
  expect(screen.getByRole("alert")).toBeTruthy();
  expect(screen.getByText("new.pdf")).toBeTruthy();
});

test.each([
  [59, 2, false],
  [61, 1, true],
])("an invoice pending for %i minutes gives %i calls and a late message: %s", async (minutes, calls, late) => {
  vi.useFakeTimers();
  const list = vi.fn<Api["listInvoices"]>().mockImplementation(async () => [pending(minutes)]);
  open(list);
  await wait(6_000);
  expect(list).toHaveBeenCalledTimes(calls);
  expect(screen.queryByText(/longer than normal/) !== null).toBe(late);
});
