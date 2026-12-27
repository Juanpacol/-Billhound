import type { components } from "./schema.ts";

type Schemas = components["schemas"];
export type CreateInvoiceResponse = Schemas["CreateInvoiceResponse"];
export type DecisionRequest = Schemas["DecisionRequest"];
export type DuplicateReason = Schemas["DuplicateReasonDto"];
export type ErrorCode = Schemas["ErrorCode"];
export type FailureReason = Schemas["FailureReasonDto"];
export type Flag = Schemas["FlagDto"];
export type InvoiceData = Schemas["InvoiceDataDto"];
export type InvoiceDetail = Schemas["InvoiceDetail"];
export type InvoiceStatus = Schemas["InvoiceStatusDto"];
export type InvoiceSummary = Schemas["InvoiceSummary"];
export type Outcome = Schemas["OutcomeDto"];

/** What the screens need from the backend. Every method can throw an ApiError. */
export interface Api {
  listInvoices(status?: InvoiceStatus): Promise<InvoiceSummary[]>;
  getInvoice(id: string): Promise<InvoiceDetail>;
  createInvoice(fileName: string): Promise<CreateInvoiceResponse>;
  /** Sends the PDF to the link that createInvoice returned. */
  uploadPdf(uploadUrl: string, pdf: Blob): Promise<void>;
  /** `before` is the data on the screen. */
  correctInvoice(id: string, before: InvoiceData, after: InvoiceData): Promise<InvoiceDetail>;
  decideInvoice(id: string, decision: DecisionRequest): Promise<InvoiceDetail>;
}

/** The screens translate the code and never show another error text. */
export class ApiError extends Error {
  readonly code: ErrorCode;

  constructor(code: ErrorCode) {
    super(code);
    this.name = "ApiError";
    this.code = code;
  }
}
