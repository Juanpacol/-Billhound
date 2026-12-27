// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { type Api, ApiError } from "../api/api.ts";
import { fakeApi } from "../api/fake.ts";
import { App } from "../app.tsx";
import { invoiceLink } from "../route.ts";
import { LanguageProvider } from "../texts/language.tsx";

const DUPLICATE = 2;
const NEW_ACCOUNT = 3;
const UNUSUAL = 4;
const CLEAN = 5;

const id = (number: number) => `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;
const click = async (name: string) => userEvent.click(await screen.findByRole("button", { name }));

/** Replaces the text of a field. */
async function write(label: string, text: string) {
  await userEvent.clear(screen.getByLabelText(label));
  await userEvent.type(screen.getByLabelText(label), text);
}

beforeEach(() => localStorage.setItem("billhound-language", "en"));
afterEach(() => {
  cleanup();
  location.hash = "";
});

function open(number: number, changes: Partial<Api> = {}) {
  const api = { ...fakeApi(), ...changes };
  location.hash = invoiceLink(id(number));
  render(
    <LanguageProvider>
      <App api={api} />
    </LanguageProvider>,
  );
  return api;
}

test("the page shows the data of the invoice", async () => {
  open(NEW_ACCOUNT);
  for (const text of ["Suministros Puente Imaginario S.L.", "ES-B00000000", "P-2026-006", "Jun 15, 2026", "€260.15"]) {
    expect(await screen.findByText(text)).toBeTruthy();
  }
});

test.each([
  [DUPLICATE, /already sent an invoice with the same number/],
  [NEW_ACCOUNT, /used the account ES00 0000 0000 0000 0000 1111/],
  [UNUSUAL, /median of the approved invoices of this supplier is €248.05/],
  [CLEAN, /has no flags/],
])("invoice %i explains its flags", async (number, reason) => {
  open(number);
  expect(await screen.findByText(reason)).toBeTruthy();
});

test("the duplicate links to the other invoice", async () => {
  open(DUPLICATE);
  await userEvent.click(await screen.findByRole("link", { name: "See the other invoice" }));
  expect(await screen.findByText(/^Approved by ana on /)).toBeTruthy();
  expect(screen.getByText("Checked by phone")).toBeTruthy();
});

test("approving asks first, then shows who decided", async () => {
  const api = open(CLEAN);
  const decide = vi.spyOn(api, "decideInvoice");
  await click("Approve");
  expect(decide).not.toHaveBeenCalled();

  await userEvent.type(screen.getByLabelText("Note (optional)"), "All good");
  await click("Yes, approve");
  expect(await screen.findByText(/^Approved by local-analyst on /)).toBeTruthy();
  expect(screen.getByText("All good")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Approve" })).toBeNull();
});

test("an invoice can be rejected without a note", async () => {
  open(DUPLICATE);
  await click("Reject");
  await click("Yes, reject");
  expect(await screen.findByText(/^Rejected by local-analyst on /)).toBeTruthy();
});

test("cancel decides nothing", async () => {
  const api = open(CLEAN);
  await click("Approve");
  await click("Cancel");
  expect(screen.getByRole("button", { name: "Approve" })).toBeTruthy();
  expect((await api.getInvoice(id(CLEAN))).status).toBe("in_review");
});

test("a decision that was already made is shown", async () => {
  const api = open(CLEAN);
  await click("Approve");
  const { data } = await api.getInvoice(id(CLEAN));
  await api.decideInvoice(id(CLEAN), { outcome: "rejected", seen: data! });

  await click("Yes, approve");
  expect((await screen.findByRole("alert")).textContent).toMatch(/already decided/);
  expect(screen.getByText(/^Rejected by /)).toBeTruthy();
});

test("a change by someone else is shown before deciding again", async () => {
  const api = open(CLEAN);
  await click("Approve");
  await userEvent.type(screen.getByLabelText("Note (optional)"), "Kept");
  const { data } = await api.getInvoice(id(CLEAN));
  await api.correctInvoice(id(CLEAN), data!, { ...data!, invoice_number: "7782" });

  await click("Yes, approve");
  const alert = await screen.findByRole("alert");
  expect(alert.textContent).toMatch(/Someone else changed this invoice/);
  expect(alert.querySelectorAll("li")).toHaveLength(1);
  expect(alert.querySelector("li")!.textContent).toBe("Number: 7781 7782");
  expect((await api.getInvoice(id(CLEAN))).status).toBe("in_review");

  await click("Approve");
  expect(screen.getByLabelText<HTMLTextAreaElement>("Note (optional)").value).toBe("Kept");
  await click("Yes, approve");
  expect(await screen.findByText(/^Approved by /)).toBeTruthy();
  expect(screen.queryByRole("alert")).toBeNull();
});

test("a correction shows the new flags and what the model read", async () => {
  open(DUPLICATE);
  await click("Correct the data");
  expect(screen.queryByRole("button", { name: "Approve" })).toBeNull();
  await write("Number", "P-2026-010");
  await write("Total", "250.5");
  await click("Save");

  expect(await screen.findByText(/^Correction saved/)).toBeTruthy();
  expect(screen.getByText(/has no flags/)).toBeTruthy();
  expect(screen.getByText("€250.50")).toBeTruthy();
  expect(screen.getByText(/^The model read: P2026\/001\. Corrected by local-analyst on /)).toBeTruthy();
  expect(screen.getByText(/^The model read: €242\.00\. /)).toBeTruthy();
  expect(screen.getAllByText(/^The model read/)).toHaveLength(2);

  // A second correction still shows what the model read, not the first correction.
  await click("Correct the data");
  await write("Number", "P-2026-011");
  await click("Save");
  expect(await screen.findByText("P-2026-011")).toBeTruthy();
  expect(screen.getByText(/^The model read: P2026\/001\. /)).toBeTruthy();

  // With the first values again, there is nothing to mark in that field.
  await click("Correct the data");
  await write("Number", "P2026/001");
  await click("Save");
  expect(await screen.findByText("P2026/001")).toBeTruthy();
  expect(screen.getAllByText(/^The model read/)).toHaveLength(1);
});

test("a correction with wrong data stays in the form", async () => {
  const api = open(CLEAN);
  const correct = vi.spyOn(api, "correctInvoice");
  await click("Correct the data");
  await write("Total", "1,234.56");
  await click("Save");
  expect(screen.getByText(/without thousands separators/)).toBeTruthy();
  expect(document.activeElement).toBe(screen.getByLabelText("Total"));
  expect(correct).not.toHaveBeenCalled();

  await write("Total", "1234.56");
  await click("Save");
  expect(await screen.findByText("£1,234.56")).toBeTruthy();
});

test("saving without changes sends nothing", async () => {
  const api = open(CLEAN);
  const correct = vi.spyOn(api, "correctInvoice");
  await click("Correct the data");
  await click("Save");
  expect(await screen.findByRole("button", { name: "Approve" })).toBeTruthy();
  expect(correct).not.toHaveBeenCalled();
});

test("a correction on outdated data is not saved and shows what changed", async () => {
  const api = open(CLEAN);
  await click("Correct the data");
  const { data } = await api.getInvoice(id(CLEAN));
  await api.correctInvoice(id(CLEAN), data!, { ...data!, invoice_number: "7782" });

  await write("Number", "9999");
  await click("Save");
  expect((await screen.findByRole("alert")).querySelector("li")!.textContent).toBe("Number: 7781 7782");
  expect((await api.getInvoice(id(CLEAN))).data!.invoice_number).toBe("7782");
});

test("a correction after a decision is not saved", async () => {
  const api = open(CLEAN);
  await click("Correct the data");
  const { data } = await api.getInvoice(id(CLEAN));
  await api.decideInvoice(id(CLEAN), { outcome: "approved", seen: data! });

  await write("Number", "9999");
  await click("Save");
  expect((await screen.findByRole("alert")).textContent).toMatch(/already decided/);
  expect(screen.queryByRole("button", { name: "Correct the data" })).toBeNull();
});

test("if the service fails, the form stays with the note", async () => {
  open(CLEAN, { decideInvoice: () => Promise.reject(new ApiError("unavailable")) });
  await click("Reject");
  await userEvent.type(screen.getByLabelText("Note (optional)"), "Wrong total");
  await click("Yes, reject");
  expect((await screen.findByRole("alert")).textContent).toMatch(/not available/);
  expect(screen.getByDisplayValue("Wrong total")).toBeTruthy();
});

test.each([
  [7, /could not read this PDF. Check the file and upload it again/],
  [8, /some data is missing or not valid. Check the file and upload it again/],
  [9, /still reading this invoice/],
])("invoice %i cannot be decided and says why", async (number, reason) => {
  open(number);
  expect(await screen.findByText(reason)).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Approve" })).toBeNull();
});

test("an invoice that does not exist says so", async () => {
  open(99);
  expect((await screen.findByRole("alert")).textContent).toBe("This invoice does not exist.");
});

test("the invoice text is never read as HTML", async () => {
  const api = fakeApi();
  const invoice = await api.getInvoice(id(CLEAN));
  const supplier_name = "<img src=x onerror=alert(1)>";
  open(CLEAN, { getInvoice: async () => ({ ...invoice, data: { ...invoice.data!, supplier_name } }) });
  expect(await screen.findByText(supplier_name)).toBeTruthy();
  expect(document.querySelector("img")).toBeNull();
});

test("the filter is the same after going back to the list", async () => {
  open(CLEAN);
  await userEvent.click(await screen.findByRole("link", { name: "Back to the list" }));
  await userEvent.click(await screen.findByRole("radio", { name: "Rejected" }));
  await userEvent.click(await screen.findByRole("link", { name: "Pretend Cleaning Services Ltd" }));
  await userEvent.click(await screen.findByRole("link", { name: "Back to the list" }));
  await waitFor(() => expect(screen.getByRole<HTMLInputElement>("radio", { name: "Rejected" }).checked).toBe(true));
});
