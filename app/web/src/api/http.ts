import { type Api, ApiError, type ErrorCode } from "./api.ts";
import type { components } from "./schema.ts";

type InvoiceList = components["schemas"]["InvoiceList"];

const ERROR_CODES: Record<ErrorCode, true> = {
  invalid_request: true,
  unauthorized: true,
  not_found: true,
  wrong_status: true,
  conflict: true,
  unavailable: true,
};

/** The person who logged in. */
export interface Session {
  /** The access token, or nothing if the person must log in again. */
  token(): Promise<string | undefined>;
  end(): Promise<void>;
}

/** Calls the real API. The API on a laptop needs no session. */
export function httpApi(baseUrl: string, session?: Session): Api {
  const base = baseUrl.replace(/\/+$/, "");

  async function call<T>(path: string, body?: object): Promise<T> {
    const headers: Record<string, string> = {};
    if (session) {
      const token = await session.token();
      if (!token) {
        await session.end();
        throw new ApiError("unauthorized");
      }
      headers.authorization = `Bearer ${token}`;
    }
    if (body) {
      headers["content-type"] = "application/json";
    }
    const response = await send(
      `${base}${path}`,
      body ? { method: "POST", headers, body: JSON.stringify(body) } : { headers },
    );
    if (!response.ok) {
      const code = await errorCode(response);
      if (code === "unauthorized") {
        await session?.end();
      }
      throw new ApiError(code);
    }
    return response.json();
  }

  const invoice = (id: string) => `/invoices/${encodeURIComponent(id)}`;

  return {
    async listInvoices(status) {
      const { invoices } = await call<InvoiceList>(status ? `/invoices?status=${status}` : "/invoices");
      return invoices;
    },
    getInvoice: (id) => call(invoice(id)),
    createInvoice: (fileName) => call("/invoices", { file_name: fileName }),
    async uploadPdf(uploadUrl, pdf) {
      // This goes to S3 without the token. The link already has the permission.
      const response = await send(uploadUrl, {
        method: "PUT",
        headers: { "content-type": "application/pdf" },
        body: pdf,
      });
      if (!response.ok) {
        throw new ApiError("unavailable");
      }
    },
    correctInvoice: (id, before, after) => call(`${invoice(id)}/corrections`, { before, after }),
    decideInvoice: (id, decision) => call(`${invoice(id)}/decision`, decision),
  };
}

async function send(url: string, init?: RequestInit): Promise<Response> {
  try {
    return await fetch(url, init);
  } catch {
    throw new ApiError("unavailable");
  }
}

/** API Gateway answers some errors by itself, and those have no code. */
async function errorCode(response: Response): Promise<ErrorCode> {
  const body = await response.json().catch(() => null);
  if (typeof body?.code === "string" && Object.hasOwn(ERROR_CODES, body.code)) {
    return body.code as ErrorCode;
  }
  return response.status === 401 ? "unauthorized" : "unavailable";
}
