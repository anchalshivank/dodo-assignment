# Design Specification - Transaction Service

## Overview
A Rust-based transaction service that handles account creation, transactions (credit/debit/transfer), and webhooks with observability built-in.

## Architecture

### Tech Stack
- **Framework**: Axum (async web framework)
- **Database**: PostgreSQL with SQLx
- **Auth**: API keys (HMAC-based) + JWT tokens
- **Observability**: OpenTelemetry (Tempo, Loki, Prometheus, Grafana, Alloy)
- **Deployment**: Docker Compose

### Database Schema

**accounts**
- Stores business accounts with balance
- Balance has CHECK constraint (>= 0)
- Indexed on email for fast lookups

**transactions**
- Three types: CREDIT, DEBIT, TRANSFER
- Constraints ensure data integrity (e.g., transfer must have both from/to accounts)
- Indexed on account IDs and timestamp for history queries

**api_keys**
- HMAC-verified keys with prefix for fast lookups
- Hash stored in DB, plaintext shown only once

**webhook_endpoints**
- URLs to notify on transaction events
- Secret for HMAC signature verification

**webhook_deliveries**
- Queue for webhook retries
- Exponential backoff (1m → 5m → 15m → 1h → 6h)
- Max 5 attempts

**idempotency_keys**
- 24-hour TTL
- Prevents duplicate transactions
- Stores full response for replay

## API Design

### Authentication
Two methods supported:
1. **API Key** (primary): `X-API-Key` header - for programmatic access
2. **JWT** (secondary): `Bearer` token - for web/mobile clients

### Transaction Flow
1. User sends transaction request
2. Idempotency check (if key provided)
3. Database transaction begins
4. Balance updated atomically
5. Transaction record created
6. Commit
7. Webhook queued asynchronously (non-blocking)

### Webhook Design
- **Async processing**: Webhooks don't block transaction API
- **Background worker**: Polls every 30s for pending deliveries
- **Signature**: HMAC-SHA256 in `X-Webhook-Signature` header
- **Retry logic**: Exponential backoff, max 5 attempts
- **Idempotent**: Receivers can safely retry

## Observability

### Distributed Tracing
- Every request gets a `trace_id` (OpenTelemetry) and `correlation_id`
- Both stored in DB for debugging
- Can trace request → transaction → webhook delivery

### Logs
- Structured JSON logs (via tracing-subscriber)
- Collected by Alloy → Loki
- Linked to traces via trace_id

### Metrics
- Exported to Prometheus
- Grafana dashboards for monitoring

## Key Features

### 1. Idempotency
- Optional `Idempotency-Key` header
- Validates request body matches (SHA-256 hash)
- Returns cached response if key exists
- 24-hour expiry

### 2. Rate Limiting
- Token bucket algorithm
- Per-account limits (100 tokens, refills at 100/sec)
- Configurable capacity and refill rate

### 3. Atomicity
- All balance updates use database transactions
- No partial state possible
- Balance constraint prevents negative balances

### 4. Authorization
- Admin context: Can operate on any account
- User context: Can only operate on own account
- Enforced at service layer

## Assumptions & Trade-offs

### Assumptions
1. **Single database**: No sharding needed at this scale
2. **Synchronous writes**: Consistency over availability (CP in CAP)
3. **Hot accounts**: Can be handled with read replicas (not implemented)
4. **No multi-region**: Single datacenter deployment
5. **Trust internal network**: No TLS between services (docker network)

### Trade-offs

**✅ Consistency over Performance**
- Every transaction hits the database
- Strong consistency guarantees
- Trade-off: Higher latency, lower throughput

**✅ Simple over Complex**
- No distributed transactions (Saga pattern)
- No event sourcing
- No CQRS
- Trade-off: Limited scalability patterns

**✅ Async Webhooks**
- Non-blocking transaction API
- Eventual consistency for notifications
- Trade-off: Webhooks may be delayed

**❌ No Caching**
- Idempotency checks hit database
- Balance reads always fresh
- Could add Redis for idempotency cache
- Trade-off: Simpler system, slightly higher DB load

**❌ No Role-Based Access Control**
- Only Admin vs User context
- No fine-grained permissions
- Trade-off: Simpler auth, less flexible

**❌ No Account Sharding**
- All accounts in single DB
- Hot accounts could bottleneck
- Could shard by account_id hash
- Trade-off: Easier to reason about, operational simplicity

## Scalability Considerations

### Current Bottlenecks
1. **Database writes**: Single master PostgreSQL
2. **Hot accounts**: High-frequency accounts
3. **Webhook worker**: Single instance

### How to Scale

**Horizontal Scaling** (with current design):
- Add read replicas for balance queries
- Multiple webhook workers (poll with SKIP LOCKED)
- API service is stateless (scale easily)

**Database Scaling** (future):
- Shard by `account_id` range or hash
- Use distributed transaction coordinator (2PC or Saga)
- Separate read/write databases (CQRS)

**Caching** (easy win):
- just use dashmap in appstate

**Hot Account Handling**:
- Detect hot accounts (metrics)
- Route to dedicated shard
- Use optimistic locking for balance updates

## Operational Considerations

### Deployment
```bash
docker compose up
```
- Postgres auto-migrates schema
- Services auto-connect
- Grafana available at :3001 (user: admin, no password)

### Monitoring
- **Logs**: Grafana → Loki
- **Traces**: Grafana → Tempo
- **Metrics**: Grafana → Prometheus
- Search by `trace_id` or `correlation_id`

### Backup & Recovery
- PostgreSQL volumes persisted
- Use `pg_dump` for backups
- Point-in-time recovery via WAL archiving (not configured)

### Security
- API keys never logged
- Passwords hashed with bcrypt
- Webhook secrets for signature verification
- JWT with RSA-256 signing

## Future Improvements

1. **Add Redis**: Cache idempotency keys, hot account balances
2. **RBAC**: Add roles (admin, user, auditor)
3. **Multi-region**: Add geo-routing, eventual consistency
4. **Event sourcing**: Store transaction log, rebuild balances
5. **Saga pattern**: For distributed transactions
6. **Circuit breaker**: For webhook delivery failures
7. **Account limits**: Spending limits, velocity checks
8. **Audit log**: Immutable log of all operations

## Testing Strategy (Not Implemented)

Would add:
- Unit tests for business logic
- Integration tests with test DB
- Load tests for webhook worker
- Chaos testing for failure scenarios
