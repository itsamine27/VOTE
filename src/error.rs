use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error as TError;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, TError)]
pub enum Error {
    #[error("database error: {0}")]
    DataBase(#[from] sqlx::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("variable error: {0}")]
    Var(#[from] std::env::VarError),
    #[error("redis error: {0}")]
    Redis(#[from] redis::RedisError),
    #[error("redis pool error: {0}")]
    RedisPool(#[from] bb8::RunError<redis::RedisError>),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("ParseIntError: {0}")]
    ParseInt(#[from] std::num::ParseIntError),
    
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        eprintln!("CRITICAL BACKEND ERROR: {:?}", self);
        match self {
            Error::DataBase(err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            }
            Error::Io(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
            Error::Var(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
            Error::Redis(err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            }
            Error::RedisPool(err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            }
            Error::Json(err) => {
                (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response()
            }
            Error::ParseInt(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
        }
    }
}
