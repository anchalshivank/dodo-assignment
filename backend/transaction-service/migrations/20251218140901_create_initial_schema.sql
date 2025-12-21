CREATE TABLE accounts(
                         id UUID PRIMARY KEY,
                         business_name VARCHAR(255) NOT NULL,
                         email VARCHAR(255) NOT NULL UNIQUE,
                         phone_number VARCHAR(50),
                         balance DECIMAL(20,2) NOT NULL DEFAULT 0.00 CHECK (balance >= 0),  -- ✅ Added CHECK
                         created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                         updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_accounts_email ON accounts(email);

CREATE TABLE api_keys(
                         id UUID PRIMARY KEY,
                         account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                         key_hash VARCHAR(255) NOT NULL UNIQUE,
                         key_prefix VARCHAR(20) NOT NULL,
                         is_active BOOLEAN NOT NULL DEFAULT TRUE,
                         created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                         last_used_at TIMESTAMP
);

CREATE INDEX idx_api_keys_key_hash ON api_keys(key_hash) WHERE is_active = TRUE;
CREATE INDEX idx_api_keys_account_id ON api_keys(account_id);

CREATE TABLE transactions(
                             id UUID PRIMARY KEY,
                             from_account_id UUID REFERENCES accounts(id) ON DELETE RESTRICT,
                             to_account_id UUID REFERENCES accounts(id) ON DELETE RESTRICT,
                             amount DECIMAL(20,2) NOT NULL CHECK (amount > 0),
                             transaction_type VARCHAR(20) NOT NULL CHECK (transaction_type IN ('CREDIT', 'DEBIT', 'TRANSFER')),
                             description TEXT,
                             created_at TIMESTAMP NOT NULL DEFAULT NOW(),

                             CONSTRAINT valid_credit CHECK (
                                 transaction_type != 'CREDIT' OR (from_account_id IS NULL AND to_account_id IS NOT NULL)
),
    CONSTRAINT valid_debit CHECK (
        transaction_type != 'DEBIT' OR (from_account_id IS NOT NULL AND to_account_id IS NULL)
    ),
    CONSTRAINT valid_transfer CHECK (
        transaction_type != 'TRANSFER' OR (from_account_id IS NOT NULL AND to_account_id IS NOT NULL)
    ),
    CONSTRAINT different_accounts CHECK (
        from_account_id IS NULL OR to_account_id IS NULL OR from_account_id != to_account_id
    )
);

CREATE INDEX idx_transactions_from_account ON transactions(from_account_id, created_at DESC);
CREATE INDEX idx_transactions_to_account ON transactions(to_account_id, created_at DESC);
CREATE INDEX idx_transactions_created_at ON transactions(created_at DESC);

CREATE TABLE webhook_endpoints (
                                   id UUID PRIMARY KEY,
                                   account_id UUID NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                                   url TEXT NOT NULL,
                                   secret VARCHAR(255) NOT NULL,
                                   is_active BOOLEAN NOT NULL DEFAULT TRUE,
                                   created_at TIMESTAMP NOT NULL DEFAULT NOW(),
                                   updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_webhook_endpoints_account_id ON webhook_endpoints(account_id) WHERE is_active = TRUE;

CREATE TABLE webhook_deliveries(
                                   id UUID PRIMARY KEY,
                                   webhook_endpoint_id UUID NOT NULL REFERENCES webhook_endpoints(id) ON DELETE CASCADE,
                                   transaction_id UUID NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                                   payload JSONB NOT NULL,
                                   status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'DELIVERED', 'FAILED')),
                                   attempts INT NOT NULL DEFAULT 0,
                                   last_attempt_at TIMESTAMP,
                                   next_retry_at TIMESTAMP,
                                   response_status_code INT,
                                   response_body TEXT,
                                   created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_webhook_deliveries_status ON webhook_deliveries(status, next_retry_at) WHERE status = 'PENDING';
CREATE INDEX idx_webhook_deliveries_transaction ON webhook_deliveries(transaction_id);

CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
RETURN NEW;
END;
$$ LANGUAGE 'plpgsql';

CREATE TRIGGER update_accounts_updated_at BEFORE UPDATE ON accounts
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_webhook_endpoints_updated_at BEFORE UPDATE ON webhook_endpoints
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();