# Goryn: Distributed Microservices Reference Stack

Production-ready monorepo scaffold for a **Distributed microservices** project with Rust systems service + Go API gateway.

## Architecture

```text
┌─────────────────────────────────────────────────────────┐
│                      Clients                            │
└───────────────┬─────────────────────────────────────────┘
                │ HTTP/JSON + JWT
        ┌───────▼────────┐      gRPC       ┌────────────────────┐
        │   go-gateway   │ ──────────────► │    rust-service    │
        │ net/http mux   │                 │ Tokio + tonic      │
        │ middleware     │                 │ SQLx + Redis       │
        └───────┬────────┘                 └───────┬────────────┘
                │                                  │
       Prometheus /metrics                 PostgreSQL + Redis
                │                                  │
                └────────── OTLP traces ───────────┘
                            (collector backend)
```

## Repository Layout

```text
.
├── .env.example
├── .github/workflows/ci.yml
├── .golangci.yml
├── .pre-commit-config.yaml
├── Makefile
├── README.md
├── go-gateway
│   ├── Dockerfile
│   ├── cmd/gateway/main.go
│   ├── docs/swagger.yaml
│   ├── go.mod
│   └── internal
│       ├── clients/rust_client.go
│       ├── config/config.go
│       ├── handlers/handlers.go
│       ├── middleware/middleware.go
│       └── observability/otel.go
├── infra
│   ├── docker-compose.yml
│   └── migrations/0001_init.sql
├── proto
│   └── user.proto
└── rust-service
    ├── Cargo.toml
    ├── Dockerfile
    ├── build.rs
    ├── src
    │   ├── config.rs
    │   ├── db.rs
    │   ├── error.rs
    │   ├── grpc.rs
    │   ├── http.rs
    │   ├── lib.rs
    │   ├── main.rs
    │   └── observability.rs
    └── tests/integration_test.rs
```

## Setup

1. Copy environment template.
   ```bash
   cp .env.example .env
   ```
2. Generate protobuf stubs.
   ```bash
   make proto-gen
   ```
3. Build and run stack.
   ```bash
   make run
   ```
4. Verify endpoints:
   - Gateway health: `http://localhost:8080/healthz`
   - Rust health: `http://localhost:8081/healthz`
   - Gateway metrics: `http://localhost:8080/metrics`
   - Rust metrics: `http://localhost:8081/metrics`

## API Docs

Swagger/OpenAPI spec scaffold exists at `go-gateway/docs/swagger.yaml` and is aligned with Swaggo annotations in handlers.

## Design Decisions

- **Distributed microservices** selected to satisfy independent deployability and layered responsibilities.
- **Go gateway with ServeMux (Go 1.22+)** gives lightweight routing + modern method/path patterns without heavy frameworks.
- **Rust tonic + Tokio** chosen for performant async gRPC + systems-level reliability.
- **SQLx** provides async PostgreSQL access with strongly typed row mapping and connection pooling for safer data access.
- **Redis** is attached as cache/pub-sub integration point for low-latency shared state/event signaling.
- **OpenTelemetry + Prometheus** provides vendor-neutral tracing and metrics for production diagnostics.
- **Docker per service + Compose** ensures reproducible local orchestration while keeping each service independently deployable.
- **Pre-commit + CI lint/test gates** enforce code quality early and consistently.

## Notes for Production Hardening

- Wire generated protobuf clients in the gateway using `make proto-gen` output.
- Add migration runner (e.g., `sqlx migrate run`) on startup or deploy pipeline.
- Add TLS, mTLS, and secret manager integration in non-local environments.
