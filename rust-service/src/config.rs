use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub service_name: String,
    pub http_addr: String,
    pub grpc_addr: String,
    pub postgres_url: String,
    pub redis_url: String,
    pub otel_endpoint: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            service_name: env::var("RUST_SERVICE_NAME")
                .unwrap_or_else(|_| "rust-service".to_string()),
            http_addr: env::var("RUST_HTTP_ADDR").unwrap_or_else(|_| "0.0.0.0:8081".to_string()),
            grpc_addr: env::var("RUST_GRPC_ADDR").unwrap_or_else(|_| "0.0.0.0:50051".to_string()),
            postgres_url: env::var("POSTGRES_URL").expect("POSTGRES_URL is required"),
            redis_url: env::var("REDIS_URL").expect("REDIS_URL is required"),
            otel_endpoint: env::var("OTEL_EXPORTER_OTLP_ENDPOINT")
                .unwrap_or_else(|_| "http://otel-collector:4317".to_string()),
        }
    }
}
