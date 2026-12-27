import { expect, test } from "vitest";
import type { InvoiceData } from "../api/api.ts";
import { type Draft, invalidFields, toData, toDraft } from "./draft.ts";

const data: InvoiceData = {
  supplier_name: "Supplier",
  supplier_tax_id: "B-1",
  invoice_number: "F-1",
  issue_date: "2026-06-15",
  total: { minor_units: 123_456, currency: "EUR" },
  bank_account: null,
};
const draft = (changes: Partial<Draft>): Draft => ({ ...toDraft("en", data), ...changes });

test.each([
  ["en", 123_456, "1234.56"],
  ["es", 123_456, "1234,56"],
  ["en", 5, "0.05"],
  ["es", 50_00, "50,00"],
] as const)("in %s, %i hundredths are written %s and read back", (language, minor_units, text) => {
  const original = { ...data, total: { minor_units, currency: "EUR" } };
  const written = toDraft(language, original);
  expect(written.total).toBe(text);
  expect(toData(written)).toEqual(original);
});

test.each([
  ["1234", 123_400],
  ["1234,5", 123_450],
  [" 0.29 ", 29],
])("the total %j is %i hundredths", (total, expected) => {
  expect(invalidFields(draft({ total }))).toEqual([]);
  expect(toData(draft({ total })).total.minor_units).toBe(expected);
});

test.each(["", "0", "-5", "1.234", "1,234.56", "1.234,56", "12a", "5."])("the total %j is not valid", (total) => {
  expect(invalidFields(draft({ total }))).toEqual(["total"]);
});

test.each([
  ["supplier_name", " "],
  ["supplier_tax_id", " - "],
  ["invoice_number", "/"],
  ["issue_date", ""],
  ["currency", "EU"],
] as const)("the field %s cannot be %j", (field, value) => {
  expect(invalidFields(draft({ [field]: value }))).toEqual([field]);
});

test("the texts are cleaned and an account without letters or digits is none", () => {
  const written = draft({ supplier_name: " New ", currency: "usd", bank_account: " - " });
  expect(toData(written)).toEqual({ ...data, supplier_name: "New", total: { minor_units: 123_456, currency: "USD" } });
});
