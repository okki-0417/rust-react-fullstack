mod handlers;
mod models;

use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(handlers::health::health))
        .route("/api/users", get(handlers::users::get_users))
        .route("/api/users/{id}", get(handlers::users::get_user))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("Failed to bind to address");

    println!("Server listening on http://127.0.0.1:8080");

    axum::serve(listener, app)
        .await
        .expect("Failed to start server");
}
