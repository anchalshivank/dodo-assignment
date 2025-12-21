# API Documentation

Base URL: `http://localhost:3000/api/v1`

Interactive docs: `http://localhost:3000/swagger-ui`

## Authentication

### Signup
```http
POST /auth/signup
Content-Type: application/json

{
  "business_name": "Acme Corp",
  "email": "billing@acme.com",
  "password": "SecurePass123!",
  "phone_number": "+919876543210"
}
```

Returns JWT token and API key (save it, shown only once).

### Login
```http
POST /auth/login
Content-Type: application/json

{
  "email": "billing@acme.com",
  "password": "SecurePass123!"
}
```

### Generate New API Key
```http
GET /auth/generate_api_key
Authorization: Bearer <jwt_token>
```

## Accounts

All endpoints require `X-API-Key` header.

### Get Balance
```http
GET /accounts/balance
X-API-Key: sk_live_...
```

### Get Account Details
```http
GET /accounts/me
X-API-Key: sk_live_...
```

## Transactions

### Credit (Admin)
```http
POST /admin/transactions/credit
X-API-Key: sk_live_...
Content-Type: application/json

{
  "to_account_id": "uuid",
  "amount": 100.50
}
```

### Debit (User - own account)
```http
POST /user/transactions/debit
X-API-Key: sk_live_...
Idempotency-Key: unique-key-123  # Optional
Content-Type: application/json

{
  "from_account_id": "uuid",
  "amount": 50.00
}
```

### Transfer
```http
POST /user/transactions/transfer
X-API-Key: sk_live_...
Idempotency-Key: unique-key-456  # Optional
Content-Type: application/json

{
  "from_account_id": "uuid",
  "to_account_id": "uuid",
  "amount": 25.75
}
```

### Transaction History
```http
GET /user/transactions/history
X-API-Key: sk_live_...
```

## Webhooks

### Register Webhook
```http
POST /webhooks
X-API-Key: sk_live_...
Content-Type: application/json

{
  "url": "https://your-app.com/webhook",
  "secret": "your-webhook-secret"
}
```

### List Webhooks
```http
GET /webhooks
X-API-Key: sk_live_...
```

### Delete Webhook
```http
DELETE /webhooks/{webhook_id}
X-API-Key: sk_live_...
```

## Webhook Payload

Your endpoint will receive:
```json
{
  "event": "transaction.created",
  "transaction": {
    "id": "uuid",
    "from_account_id": "uuid",
    "to_account_id": "uuid",
    "amount": 100.50,
    "transaction_type": "TRANSFER",
    "created_at": "2025-01-01T12:00:00"
  }
}
```

Headers include `X-Webhook-Signature` for verification.

## Error Responses

All errors follow this format:
```json
{
  "message": "Error description",
  "data": null
}
```

Status codes: 400 (validation), 401 (unauthorized), 404 (not found), 409 (conflict), 429 (rate limit), 500 (server error)
```

## Update `README.md`:

```markdown
# Transaction Service

A production-ready transaction service built with Rust, featuring accounts, transactions, webhooks, and full observability.

## Features

✅ Account management with balance tracking  
✅ Credit/Debit/Transfer operations  
✅ Webhook notifications with retry  
✅ Idempotency keys for duplicate prevention  
✅ Rate limiting per account  
✅ Full observability (logs, traces, metrics)  
✅ OpenAPI/Swagger documentation  

## Quick Start

```bash
# Clone repo
git clone <your-repo>
cd transaction-service

# Start everything
docker compose up

# API available at http://localhost:3000
# Swagger UI at http://localhost:3000/swagger-ui
# Grafana at http://localhost:3001 (user: admin, no password)
```

That's it! The database will auto-migrate.

## Example Usage

### 1. Create an account
```bash
curl -X POST http://localhost:3000/api/v1/auth/signup \
  -H "Content-Type: application/json" \
  -d '{
    "business_name": "Test Corp",
    "email": "test@example.com",
    "password": "SecurePass123!",
    "phone_number": "+919876543210"
  }'
```

Save the `api_key` from the response!

### 2. Check balance
```bash
curl http://localhost:3000/api/v1/accounts/balance \
  -H "X-API-Key: sk_live_YOUR_KEY_HERE"
```

### 3. Credit account (admin)
```bash
curl -X POST http://localhost:3000/api/v1/admin/transactions/credit \
  -H "X-API-Key: sk_live_YOUR_KEY_HERE" \
  -H "Content-Type: application/json" \
  -d '{
    "to_account_id": "YOUR_ACCOUNT_ID",
    "amount": 1000.00
  }'
```

### 4. Register webhook
```bash
curl -X POST http://localhost:3000/api/v1/webhooks \
  -H "X-API-Key: sk_live_YOUR_KEY_HERE" \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://webhook.site/your-unique-url",
    "secret": "my-secret-key"
  }'
```

Use [webhook.site](https://webhook.site) to test webhook delivery!

## Documentation

- **API Reference**: See [API.md](./API.md) or `/swagger-ui`
- **Design & Architecture**: See [DESIGN.md](./DESIGN.md)

## Tech Stack

- **Rust** + Axum (web framework)
- **PostgreSQL** (database)
- **SQLx** (database driver)
- **OpenTelemetry** (observability)
- **Docker Compose** (orchestration)

## Project Structure

```
├── backend/transaction-service/
│   ├── src/
│   │   ├── controller/     # API handlers
│   │   ├── services/       # Business logic
│   │   ├── repositories/   # Database access
│   │   ├── middleware/     # Auth, rate limit, etc.
│   │   ├── models/         # Data models
│   │   └── workers/        # Background jobs
│   ├── migrations/         # Database migrations
│   └── Cargo.toml
├── observability/          # Grafana stack configs
├── docker-compose.yml
├── DESIGN.md              # Architecture doc
└── README.md
```

## Development

```bash
docker-compose up
```

## Environment Variables

Set in `docker-compose.yml` or `.env`:

```bash
DATABASE_URL=postgres://user:pass@host/db
RUST_LOG=info
OTEL_EXPORTER_OTLP_ENDPOINT=http://alloy:4318
```

## Troubleshooting

**Issue**: Services can't connect to database  
**Fix**: Wait 10s for postgres to initialize, or check `docker compose logs postgres`

**Issue**: Webhook not delivered  
**Fix**: Check webhook worker logs: `docker compose logs transaction-service`

**Issue**: Rate limited  
**Fix**: Wait or increase limits in `src/middleware/rate_limit.rs`
