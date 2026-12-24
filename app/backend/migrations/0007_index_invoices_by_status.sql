-- no-transaction
CREATE INDEX ASYNC IF NOT EXISTS invoices_by_status ON invoices (status, created_at);
