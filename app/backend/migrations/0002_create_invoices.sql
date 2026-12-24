-- no-transaction
CREATE TABLE IF NOT EXISTS invoices (
    id UUID PRIMARY KEY,
    file_name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL
        CHECK (status IN ('pending', 'in_review', 'failed', 'approved', 'rejected')),
    failure TEXT CHECK (failure IN ('unreadable', 'invalid_data')),

    -- The clean tax ID, to find the supplier. The other texts are the original.
    supplier_id TEXT REFERENCES suppliers (tax_id),
    supplier_name TEXT,
    supplier_tax_id TEXT,
    invoice_number TEXT,
    issue_date DATE,
    total_minor_units BIGINT,
    currency TEXT,
    bank_account TEXT,

    -- How the model read it, and the limits of the fraud rules.
    model TEXT,
    prompt_version TEXT,
    input_tokens BIGINT,
    output_tokens BIGINT,
    times_median BIGINT,
    min_approved_invoices BIGINT
);
