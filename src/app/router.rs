use axum::{
    Router,
    routing::{get, post},
};

pub fn router_root() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/hello", post(hello))
}

async fn root() -> &'static str {
    "Welcome to the root!"
}

async fn hello() -> &'static str {
    "Hello, world!"
}
