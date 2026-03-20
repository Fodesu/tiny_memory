mod listener;
mod router;

use axum::{Router, serve};

pub struct App {}

impl App {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn run(&self) {
        let app = Router::new().merge(router::router_root());
        let listener = listener::listener().await;

        let server = serve(listener, app);
        server.await.unwrap();
    }
}
