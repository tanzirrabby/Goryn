FROM rust:1.86-bookworm AS builder
WORKDIR /app
COPY rust-service ./rust-service
COPY proto ./proto
WORKDIR /app/rust-service
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/rust-service/target/release/rust-service /usr/local/bin/rust-service
EXPOSE 8081 50051
CMD ["rust-service"]
