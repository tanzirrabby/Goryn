use rust_service::config::AppConfig;

#[test]
fn loads_defaults_when_optional_envs_missing() {
    std::env::set_var(
        "POSTGRES_URL",
        "postgres://postgres:postgres@localhost:5432/app",
    );
    std::env::set_var("REDIS_URL", "redis://localhost:6379");

    let cfg = AppConfig::from_env();

    assert_eq!(cfg.service_name, "rust-service");
    assert_eq!(cfg.http_addr, "0.0.0.0:8081");
    assert_eq!(cfg.grpc_addr, "0.0.0.0:50051");
}
