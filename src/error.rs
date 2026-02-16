use axum::http::StatusCode;
use axum::response::IntoResponse;

#[allow(dead_code)]
#[derive(Debug)]
pub enum AppError {
    JsonError(serde_json::Error),
    WebSocketError(axum::Error),
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::JsonError(e)
    }
}

impl From<axum::Error> for AppError {
    fn from(e: axum::Error) -> Self {
        AppError::WebSocketError(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::JsonError(e) => {
                (StatusCode::BAD_REQUEST, format!("JSON error: {}", e)).into_response()
            }
            AppError::WebSocketError(e) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("WebSocket error: {}", e),
            )
                .into_response(),
        }
    }
}
