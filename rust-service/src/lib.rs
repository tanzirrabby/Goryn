pub mod config;
pub mod db;
pub mod error;
pub mod grpc;
pub mod http;
pub mod observability;

pub mod proto {
    tonic::include_proto!("user.v1");
}
