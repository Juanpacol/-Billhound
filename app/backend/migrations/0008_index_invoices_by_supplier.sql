-- no-transaction
CREATE INDEX ASYNC IF NOT EXISTS invoices_by_supplier ON invoices (supplier_id, created_at);
