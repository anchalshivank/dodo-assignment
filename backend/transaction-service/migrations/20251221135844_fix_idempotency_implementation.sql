-- Add migration script here
ALTER TABLE transactions DROP COLUMN IF EXISTS idempotency_key;

CREATE TABLE idempotency_keys (
                                  idempotency_key VARCHAR(255) PRIMARY KEY,
                                  account_id UUID NOT NULL REFERENCES accounts(id),
                                  endpoint VARCHAR(100) NOT NULL,
                                  request_body_hash VARCHAR(64) NOT NULL,
                                  transaction_id UUID REFERENCES transactions(id),
                                  response_status_code INT NOT NULL,
                                  response_body JSONB NOT NULL,
                                  created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                                  expires_at TIMESTAMP NOT NULL DEFAULT (NOW() + INTERVAL '24 hours')
);

CREATE INDEX idx_idempotency_keys_account ON idempotency_keys(account_id);
CREATE INDEX idx_idempotency_keys_expires ON idempotency_keys(expires_at);
CREATE INDEX idx_idempotency_keys_transaction ON idempotency_keys(transaction_id);