-- no-transaction
CREATE INDEX ASYNC IF NOT EXISTS invoices_by_date ON invoices (created_at);
