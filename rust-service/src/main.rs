use std::{net::SocketAddr, sync::Arc};

use redis::aio::ConnectionManager;
use rust_service::{
    config::AppConfig,
    db,
    grpc::UserGrpcService,
    http::{self, HttpState},
    observability,
    proto::user_service_server::UserServiceServer,
};
use tonic::transport::Server;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = AppConfig::from_env();
    observability::init_tracing(&cfg.service_name, &cfg.otel_endpoint)?;

    let pool = db::connect_pool(&cfg.postgres_url).await?;
    let redis_client = redis::Client::open(cfg.redis_url.clone())?;
    let redis = Arc::new(ConnectionManager::new(redis_client).await?);

    let grpc_service = UserGrpcService::new(pool.clone(), redis.clone());

    let grpc_addr: SocketAddr = cfg.grpc_addr.parse()?;
    let http_addr: SocketAddr = cfg.http_addr.parse()?;

    let http_state = HttpState {
        pool,
        service_name: Arc::new(cfg.service_name.clone()),
    };

    let http_server = axum::serve(
        tokio::net::TcpListener::bind(http_addr).await?,
        http::router(http_state),
    );

    let grpc_server = Server::builder()
        .add_service(UserServiceServer::new(grpc_service))
        .serve(grpc_addr);

    tokio::try_join!(http_server, grpc_server)?;
    Ok(())
}
