//! 统一错误类型，实现 axum IntoResponse。

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

use crate::domain::CartError;
use crate::flows::cart_flow::FlowError;

#[derive(Debug)]
pub enum AppError {
    Domain(CartError),
    Flow(FlowError),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Db(e)
    }
}

impl From<FlowError> for AppError {
    fn from(e: FlowError) -> Self {
        Self::Flow(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match &self {
            AppError::Domain(e) => (StatusCode::BAD_REQUEST, e.to_string()),
            AppError::Flow(FlowError::Domain(e)) => (StatusCode::BAD_REQUEST, e.to_string()),
            AppError::Flow(FlowError::Db(_)) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "数据库错误".to_string(),
            ),
            AppError::Db(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "数据库错误".to_string(),
            ),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}
