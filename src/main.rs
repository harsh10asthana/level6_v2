mod state;
mod models;
mod routes;

use axum::{routing::{get, post}, Router};
use tokio::net::TcpListener;

use state::AppState;
use routes::{get_users, add_user};

#[tokio::main]
async fn main() {
    let state = AppState::new();

    let app = Router::new()
        .route("/users", get(get_users))
        .route("/users", post(add_user))    
        .with_state(state);

    // Bind a TCP listener
    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on http://{}", listener.local_addr().unwrap());

    

    // ✅ Use axum::serve instead of axum::Server::bind
    axum::serve(listener, app).await.unwrap();
}
