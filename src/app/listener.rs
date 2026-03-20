use tokio::net::TcpListener;

pub async fn listener() -> TcpListener {
    tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap()
}
