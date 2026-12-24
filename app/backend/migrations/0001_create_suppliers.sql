-- no-transaction
CREATE TABLE IF NOT EXISTS suppliers (
    -- The clean tax ID, with only letters and digits.
    tax_id TEXT PRIMARY KEY,
    -- Goes up when an invoice of the supplier is added or corrected.
    version BIGINT NOT NULL
);
