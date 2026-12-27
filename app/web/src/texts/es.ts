import type { Texts } from "./texts.ts";

export const es: Texts = {
  language: "Idioma",
  loading: "Cargando",
  status: {
    pending: "Leyendo",
    in_review: "Por revisar",
    failed: "Con error",
    approved: "Aprobada",
    rejected: "Rechazada",
  },
  flag: {
    duplicate: "Posible duplicado",
    bank_account_change: "Cambió la cuenta bancaria",
    unusual_amount: "Monto inusual",
  },
  error: {
    invalid_request: "Hay datos que no son válidos. Revísalos e intenta de nuevo.",
    unauthorized: "Tu sesión terminó. Inicia sesión otra vez.",
    not_found: "Esta factura no existe.",
    wrong_status: "El estado de esta factura no permite hacer eso.",
    conflict: "Otra persona cambió esta factura. Revísala de nuevo.",
    unavailable: "El servicio no está disponible. Intenta de nuevo en un momento.",
  },
};
