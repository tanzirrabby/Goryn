FROM golang:1.22-bookworm AS builder
WORKDIR /app
COPY go-gateway ./go-gateway
WORKDIR /app/go-gateway
RUN go mod download
RUN CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -o /gateway ./cmd/gateway

FROM gcr.io/distroless/base-debian12
COPY --from=builder /gateway /gateway
EXPOSE 8080
ENTRYPOINT ["/gateway"]
