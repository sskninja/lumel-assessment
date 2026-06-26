use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct Reservation {
    pub id: Uuid,
    pub message: String,
    pub waitlist_position: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct SetInventory {
    pub inventory: u32,
    pub user_id: Uuid, // To mock admin check
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct InventoryResponse {
    pub message: String,
    pub inventory: u32,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct GetUser {
    pub token: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct CheckStatus {
    pub user_id: Uuid,
}

#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
pub struct StatusResponse {
    pub inventory_available: u32,
    pub waitlist_size: usize,
}
