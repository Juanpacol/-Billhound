-- no-transaction
CREATE TABLE IF NOT EXISTS flags (
    invoice_id UUID NOT NULL REFERENCES invoices (id),
    -- Keeps the order of the flags, from 0.
    position BIGINT NOT NULL,
    kind TEXT NOT NULL
        CHECK (kind IN ('duplicate', 'bank_account_change', 'unusual_amount')),
    matching_invoice_id UUID REFERENCES invoices (id),
    duplicate_reason TEXT
        CHECK (duplicate_reason IN ('same_number', 'same_amount_and_date')),
    previous_account TEXT,
    median_minor_units BIGINT,
    median_currency TEXT,
    PRIMARY KEY (invoice_id, position)
);
