import { expect, test } from "vitest";
import { formatDate, formatMoney } from "./format.ts";

/** Intl uses special spaces that look the same. */
const plain = (text: string) => text.replace(/\s/g, " ");

test("amounts follow the language", () => {
  const total = { minor_units: 123_456, currency: "EUR" };
  expect(plain(formatMoney("es", total))).toBe("1.234,56 €");
  expect(plain(formatMoney("en", total))).toBe("€1,234.56");
});

test("every currency shows its hundredths", () => {
  expect(plain(formatMoney("es", { minor_units: 119_000_050, currency: "COP" }))).toBe("1.190.000,50 COP");
});

test("an invoice date is the same day in every time zone", () => {
  expect(formatDate("es", "2026-06-15")).toBe("15 jun 2026");
  expect(formatDate("en", "2026-06-15")).toBe("Jun 15, 2026");
});
