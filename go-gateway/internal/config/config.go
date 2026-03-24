package config

import "os"

type Config struct {
	ServiceName     string
	HTTPAddr        string
	RustGRPCAddr    string
	JWTSecret       string
	RedisAddr       string
	OTLPEndpoint    string
	RateLimitPerSec int
}

func getenv(key, fallback string) string {
	if v := os.Getenv(key); v != "" {
		return v
	}
	return fallback
}

func Load() Config {
	return Config{
		ServiceName:     getenv("GO_SERVICE_NAME", "go-gateway"),
		HTTPAddr:        getenv("GO_HTTP_ADDR", ":8080"),
		RustGRPCAddr:    getenv("RUST_GRPC_TARGET", "rust-service:50051"),
		JWTSecret:       os.Getenv("JWT_SECRET"),
		RedisAddr:       getenv("REDIS_ADDR", "redis:6379"),
		OTLPEndpoint:    getenv("OTEL_EXPORTER_OTLP_ENDPOINT", "otel-collector:4317"),
		RateLimitPerSec: 100,
	}
}
