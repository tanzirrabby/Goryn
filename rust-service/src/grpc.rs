use std::sync::Arc;

use redis::{aio::ConnectionManager, AsyncCommands};
use sqlx::PgPool;
use tonic::{Request, Response, Status};
use tracing::instrument;

use crate::{
    db,
    error::AppError,
    proto::{
        user_service_server::UserService, GetUserRequest, GetUserResponse, HealthRequest,
        HealthResponse,
    },
};

#[derive(Clone)]
pub struct UserGrpcService {
    pub pool: PgPool,
    pub redis: Arc<ConnectionManager>,
}

impl UserGrpcService {
    pub fn new(pool: PgPool, redis: Arc<ConnectionManager>) -> Self {
        Self { pool, redis }
    }
}

#[tonic::async_trait]
impl UserService for UserGrpcService {
    #[instrument(skip(self))]
    async fn get_user(
        &self,
        request: Request<GetUserRequest>,
    ) -> Result<Response<GetUserResponse>, Status> {
        let user_id = request.into_inner().id;

        let mut redis_conn = self.redis.as_ref().clone();
        let _: Result<String, _> = redis_conn.ping().await;

        let user = db::get_user_by_id(&self.pool, user_id)
            .await
            .map_err(|err| match err {
                AppError::NotFound => Status::not_found("user not found"),
                _ => Status::internal("internal error"),
            })?;

        Ok(Response::new(GetUserResponse {
            id: user.id,
            email: user.email,
            display_name: user.display_name,
            created_at: user.created_at.to_rfc3339(),
        }))
    }

    async fn health(
        &self,
        _request: Request<HealthRequest>,
    ) -> Result<Response<HealthResponse>, Status> {
        Ok(Response::new(HealthResponse {
            status: "ok".to_string(),
        }))
    }
}
