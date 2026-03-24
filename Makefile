.PHONY: build test run lint proto-gen fmt

build:
	cargo build --manifest-path rust-service/Cargo.toml
	cd go-gateway && go build ./...

test:
	cargo test --manifest-path rust-service/Cargo.toml
	cd go-gateway && go test ./...

run:
	docker compose -f infra/docker-compose.yml up --build

lint:
	cargo fmt --manifest-path rust-service/Cargo.toml -- --check
	cargo clippy --manifest-path rust-service/Cargo.toml --all-targets --all-features -- -D warnings
	cd go-gateway && golangci-lint run ./...

fmt:
	cargo fmt --manifest-path rust-service/Cargo.toml
	cd go-gateway && go fmt ./...

proto-gen:
	protoc -I proto --go_out=. --go-grpc_out=. proto/user.proto
	cd rust-service && cargo build
