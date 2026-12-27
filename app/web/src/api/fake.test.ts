import { afterEach, expect, test, vi } from "vitest";
import type { InvoiceData } from "./api.ts";
import { fakeApi } from "./fake.ts";

afterEach(() => vi.useRealTimers());

const id = (number: number) => `00000000-0000-0000-0000-00000000000${number}`;
const DUPLICATE = id(2);
const NEW_ACCOUNT = id(3);

async function dataOf(api: ReturnType<typeof fakeApi>, invoice: string): Promise<InvoiceData> {
  return (await api.getInvoice(invoice)).data!;
}

test("the samples cover every status and every flag", async () => {
  const invoices = await fakeApi().listInvoices();
  expect(new Set(invoices.map((invoice) => invoice.status))).toEqual(
    new Set(["pending", "in_review", "failed", "approved", "rejected"]),
  );
  expect(new Set(invoices.flatMap((invoice) => invoice.flags.map((flag) => flag.type)))).toEqual(
    new Set(["duplicate", "bank_account_change", "unusual_amount"]),
  );
});

test("the list is newest first and can show one status", async () => {
  const api = fakeApi();
  const dates = (await api.listInvoices()).map((invoice) => invoice.created_at);
  expect(dates).toEqual(dates.toSorted().reverse());
  const failed = await api.listInvoices("failed");
  expect(failed.map((invoice) => invoice.status)).toEqual(["failed", "failed"]);
});

test("an uploaded invoice moves to in review after a few seconds", async () => {
  vi.useFakeTimers();
  const api = fakeApi();
  const { id, upload_url } = await api.createInvoice("new.pdf");
  await api.uploadPdf(upload_url, new Blob(["%PDF"]));
  expect((await api.getInvoice(id)).status).toBe("pending");

  vi.advanceTimersByTime(5_000);
  const invoice = await api.getInvoice(id);
  expect(invoice.status).toBe("in_review");
  expect(invoice.data).not.toBeNull();
  expect(invoice.pdf_url).toMatch(/^blob:/);
});

test("a correction keeps the old value and removes the flag of its field", async () => {
  const api = fakeApi();
  const before = await dataOf(api, NEW_ACCOUNT);
  const after = { ...before, bank_account: "ES00 0000 0000 0000 0000 1111" };
  const invoice = await api.correctInvoice(NEW_ACCOUNT, before, after);
  expect(invoice.data).toEqual(after);
  expect(invoice.flags).toEqual([]);
  expect(invoice.corrections).toMatchObject([{ before, after, analyst: "local-analyst" }]);
});

test("nobody decides or corrects with outdated data", async () => {
  const api = fakeApi();
  const seen = await dataOf(api, DUPLICATE);
  const after = { ...seen, invoice_number: "P-2026-009" };
  await api.correctInvoice(DUPLICATE, seen, after);

  await expect(api.decideInvoice(DUPLICATE, { outcome: "approved", seen })).rejects.toMatchObject({ code: "conflict" });
  await expect(api.correctInvoice(DUPLICATE, seen, after)).rejects.toMatchObject({ code: "conflict" });
  expect((await api.getInvoice(DUPLICATE)).status).toBe("in_review");
});

test("a decision is final", async () => {
  const api = fakeApi();
  const seen = await dataOf(api, DUPLICATE);
  const invoice = await api.decideInvoice(DUPLICATE, { outcome: "rejected", seen, note: " " });
  expect(invoice).toMatchObject({ status: "rejected", decision: { outcome: "rejected", note: null } });

  await expect(api.decideInvoice(DUPLICATE, { outcome: "approved", seen })).rejects.toMatchObject({
    code: "wrong_status",
  });
});

test("an unknown invoice is not found", async () => {
  await expect(fakeApi().getInvoice(id(0))).rejects.toMatchObject({ code: "not_found" });
});

test("changing a result does not change the saved invoice", async () => {
  const api = fakeApi();
  (await dataOf(api, DUPLICATE)).total.minor_units = 1;
  expect((await dataOf(api, DUPLICATE)).total.minor_units).toBe(24_200);
});
