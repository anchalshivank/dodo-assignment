-- Add migration script here
ALTER TABLE transactions
ADD COLUMN idempotency_key VARCHAR(255) UNIQUE;

CREATE UNIQUE INDEX idx_transactions_idempotency_key
ON transactions(idempotency_key);