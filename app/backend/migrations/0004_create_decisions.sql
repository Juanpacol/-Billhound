-- no-transaction
CREATE TABLE IF NOT EXISTS decisions (
    -- As the key, it allows only one decision for each invoice.
    invoice_id UUID PRIMARY KEY REFERENCES invoices (id),
    outcome TEXT NOT NULL CHECK (outcome IN ('approved', 'rejected')),
    analyst TEXT NOT NULL,
    note TEXT,
    decided_at TIMESTAMPTZ NOT NULL
);
