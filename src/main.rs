mod app;
mod core;
mod memory;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    let app = app::App::new();

    app.run().await;
}
