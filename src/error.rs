use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub enum AppError {
    NotAllowed,
    ReservationExists,
    InventoryFull,
    InvalidToken,
    NotFound,
    InternalServerError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::NotAllowed => (StatusCode::FORBIDDEN, "Not allowed"),
            AppError::ReservationExists => (StatusCode::CONFLICT, "Reservation already exists"),
            AppError::InventoryFull => (StatusCode::CONFLICT, "Inventory full (added to waitlist)"),
            AppError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not found"),
            AppError::InternalServerError(ref msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, msg.as_str())
            }
        };

        let body = Json(json!({
            "error": error_message,
        }));

        (status, body).into_response()
    }
}
