use axum::{Json, extract::State, http::StatusCode};
use crate::{models::User, state::AppState};

pub async fn get_users(State(state): State<AppState>) -> Json<Vec<User>> {
    let users = state.users.lock().unwrap();
    Json(users.clone())
}

pub async fn add_user(State(state): State<AppState>, Json(user): Json<User>) -> StatusCode {
    let mut users = state.users.lock().unwrap();
    users.push(user);
    StatusCode::CREATED
}
