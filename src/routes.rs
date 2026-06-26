use crate::{
    error::AppError,
    models::{CheckStatus, GetUser, InventoryResponse, SetInventory, StatusResponse},
    state::SharedState,
};
use axum::{Json, extract::State};
use uuid::Uuid;

#[utoipa::path(
    post,
    path = "/inventory",
    request_body = SetInventory,
    responses(
        (status = 200, description = "Inventory set successfully", body = InventoryResponse),
        (status = 403, description = "Not allowed")
    )
)]
pub async fn set_inventory(
    State(state): State<SharedState>,
    Json(payload): Json<SetInventory>,
) -> Result<Json<InventoryResponse>, AppError> {
    // Mock admin check. Real app would extract a JWT and verify role.
    if payload.user_id == Uuid::nil() {
        return Err(AppError::NotAllowed);
    }

    let mut state = state
        .write()
        .map_err(|_| AppError::InternalServerError("Lock error".to_string()))?;
    state.inventory = payload.inventory;

    Ok(Json(InventoryResponse {
        message: "Inventory updated".to_string(),
        inventory: state.inventory,
    }))
}

#[utoipa::path(
    post,
    path = "/reserve",
    request_body = GetUser,
    responses(
        (status = 200, description = "Item reserved successfully", body = String),
        (status = 409, description = "Inventory full or reservation already exists")
    )
)]
pub async fn set_reservation_by_user(
    State(state): State<SharedState>,
    Json(_payload): Json<GetUser>,
) -> Result<Json<String>, AppError> {
    // In a real app we'd decode the JWT token from `payload.token`
    // For this mock, we'll just generate a random user id
    let user_id = Uuid::new_v4();

    let mut state = state
        .write()
        .map_err(|_| AppError::InternalServerError("Lock error".to_string()))?;

    if state.reservations.contains_key(&user_id) {
        return Err(AppError::ReservationExists);
    }

    if state.inventory > 0 {
        state.inventory -= 1;
        state.reservations.insert(user_id, ());
        Ok(Json(format!(
            "Reserved successfully! Reservation ID: {}",
            user_id
        )))
    } else {
        state.waitlist.push_back(user_id);
        Err(AppError::InventoryFull)
    }
}

#[utoipa::path(
    post,
    path = "/status",
    request_body = CheckStatus,
    responses(
        (status = 200, description = "Current status retrieved successfully", body = StatusResponse)
    )
)]
pub async fn check_status(
    State(state): State<SharedState>,
    Json(_payload): Json<CheckStatus>,
) -> Result<Json<StatusResponse>, AppError> {
    let state = state
        .read()
        .map_err(|_| AppError::InternalServerError("Lock error".to_string()))?;

    Ok(Json(StatusResponse {
        inventory_available: state.inventory,
        waitlist_size: state.waitlist.len(),
    }))
}
