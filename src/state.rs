use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Default)]
pub struct AppState {
    pub inventory: u32,
    pub reservations: HashMap<Uuid, ()>,
    pub waitlist: VecDeque<Uuid>,
}

pub type SharedState = Arc<RwLock<AppState>>;

pub fn init_state() -> SharedState {
    Arc::new(RwLock::new(AppState::default()))
}
