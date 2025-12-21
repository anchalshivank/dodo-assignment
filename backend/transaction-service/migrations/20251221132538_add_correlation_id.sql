-- accounts table (signup creates this)
ALTER TABLE accounts
    ADD COLUMN correlation_id VARCHAR(255),
    ADD COLUMN trace_id VARCHAR(32);

CREATE INDEX idx_accounts_correlation_id ON accounts(correlation_id);
CREATE INDEX idx_accounts_trace_id ON accounts(trace_id);

-- transactions table
ALTER TABLE transactions
    ADD COLUMN correlation_id VARCHAR(255),
    ADD COLUMN trace_id VARCHAR(32);

CREATE INDEX idx_transactions_correlation_id ON transactions(correlation_id);
CREATE INDEX idx_transactions_trace_id ON transactions(trace_id);

-- api_keys table (key generation is a request)
ALTER TABLE api_keys
    ADD COLUMN correlation_id VARCHAR(255),
    ADD COLUMN trace_id VARCHAR(32);

CREATE INDEX idx_api_keys_correlation_id ON api_keys(correlation_id);
CREATE INDEX idx_api_keys_trace_id ON api_keys(trace_id);

-- webhook_endpoints table (webhook registration is a request)
ALTER TABLE webhook_endpoints
    ADD COLUMN correlation_id VARCHAR(255),
    ADD COLUMN trace_id VARCHAR(32);

CREATE INDEX idx_webhook_endpoints_correlation_id ON webhook_endpoints(correlation_id);
CREATE INDEX idx_webhook_endpoints_trace_id ON webhook_endpoints(trace_id);

-- webhook_deliveries table (webhook send is an operation)
ALTER TABLE webhook_deliveries
    ADD COLUMN correlation_id VARCHAR(255),
    ADD COLUMN trace_id VARCHAR(32);

CREATE INDEX idx_webhook_deliveries_correlation_id ON webhook_deliveries(correlation_id);
CREATE INDEX idx_webhook_deliveries_trace_id ON webhook_deliveries(trace_id);