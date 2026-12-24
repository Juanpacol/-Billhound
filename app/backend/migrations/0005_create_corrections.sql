-- no-transaction
CREATE TABLE IF NOT EXISTS corrections (
    invoice_id UUID NOT NULL REFERENCES invoices (id),
    -- Keeps the order of the corrections, from 0.
    position BIGINT NOT NULL,
    analyst TEXT NOT NULL,
    corrected_at TIMESTAMPTZ NOT NULL,

    before_supplier_name TEXT NOT NULL,
    before_supplier_tax_id TEXT NOT NULL,
    before_invoice_number TEXT NOT NULL,
    before_issue_date DATE NOT NULL,
    before_total_minor_units BIGINT NOT NULL,
    before_currency TEXT NOT NULL,
    before_bank_account TEXT,

    after_supplier_name TEXT NOT NULL,
    after_supplier_tax_id TEXT NOT NULL,
    after_invoice_number TEXT NOT NULL,
    after_issue_date DATE NOT NULL,
    after_total_minor_units BIGINT NOT NULL,
    after_currency TEXT NOT NULL,
    after_bank_account TEXT,

    PRIMARY KEY (invoice_id, position)
);
