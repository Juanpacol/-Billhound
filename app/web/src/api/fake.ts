import { type Api, ApiError, type Flag, type InvoiceData, type InvoiceDetail, type InvoiceSummary } from "./api.ts";
import { pending, readData, sampleInvoices } from "./samples.ts";

const READ_TIME = 4_000;
const ANALYST = "local-analyst";

/**
 * Keeps invoices in memory and gives the same errors as the API. The data goes
 * back to the start when the page reloads.
 */
export function fakeApi(): Api {
  const invoices = new Map(sampleInvoices().map((invoice) => [invoice.id, invoice]));

  function find(id: string): InvoiceDetail {
    const invoice = invoices.get(id);
    if (!invoice) {
      throw new ApiError("not_found");
    }
    return invoice;
  }

  /** The invoice, if it is in review and still has the data on the screen. */
  function review(id: string, seen: InvoiceData): InvoiceDetail {
    const invoice = find(id);
    if (invoice.status !== "in_review") {
      throw new ApiError("wrong_status");
    }
    if (!invoice.data || !sameData(invoice.data, seen)) {
      throw new ApiError("conflict");
    }
    return invoice;
  }

  function save(invoice: InvoiceDetail): InvoiceDetail {
    invoices.set(invoice.id, invoice);
    return structuredClone(invoice);
  }

  return {
    async listInvoices(status) {
      return [...invoices.values()]
        .filter((invoice) => !status || invoice.status === status)
        .sort((a, b) => b.created_at.localeCompare(a.created_at))
        .slice(0, 100)
        .map(summary);
    },

    async getInvoice(id) {
      return structuredClone(find(id));
    },

    async createInvoice(fileName) {
      const id = crypto.randomUUID();
      save(pending(id, fileName, new Date().toISOString()));
      return { id, upload_url: `fake:${id}` };
    },

    async uploadPdf(uploadUrl, pdf) {
      const invoice = find(uploadUrl.replace("fake:", ""));
      const pdfUrl = URL.createObjectURL(pdf);
      setTimeout(() => {
        save({ ...invoice, status: "in_review", data: readData(invoice.file_name), pdf_url: pdfUrl });
      }, READ_TIME);
    },

    async correctInvoice(id, before, after) {
      const invoice = review(id, before);
      const correction = { before, after, analyst: ANALYST, corrected_at: new Date().toISOString() };
      return save({
        ...invoice,
        data: after,
        flags: invoice.flags.filter((flag) => stillApplies(flag, before, after)),
        corrections: [...invoice.corrections, correction],
      });
    },

    async decideInvoice(id, { outcome, seen, note }) {
      const invoice = review(id, seen);
      return save({
        ...invoice,
        status: outcome,
        decision: { outcome, analyst: ANALYST, note: note?.trim() ? note : null, decided_at: new Date().toISOString() },
      });
    },
  };
}

function summary({ id, file_name, created_at, status, data, flags }: InvoiceDetail): InvoiceSummary {
  return structuredClone({
    id,
    file_name,
    created_at,
    status,
    supplier_name: data?.supplier_name ?? null,
    invoice_number: data?.invoice_number ?? null,
    total: data?.total ?? null,
    flags,
  });
}

/** The fake has no fraud rules. A flag goes away when its field changes. */
function stillApplies(flag: Flag, before: InvoiceData, after: InvoiceData): boolean {
  switch (flag.type) {
    case "duplicate":
      return before.invoice_number === after.invoice_number;
    case "bank_account_change":
      return before.bank_account === after.bank_account;
    case "unusual_amount":
      return before.total.minor_units === after.total.minor_units;
  }
}

function sameData(a: InvoiceData, b: InvoiceData): boolean {
  return (
    a.supplier_name === b.supplier_name &&
    a.supplier_tax_id === b.supplier_tax_id &&
    a.invoice_number === b.invoice_number &&
    a.issue_date === b.issue_date &&
    a.total.minor_units === b.total.minor_units &&
    a.total.currency === b.total.currency &&
    (a.bank_account ?? null) === (b.bank_account ?? null)
  );
}
