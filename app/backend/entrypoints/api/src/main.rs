use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    println!("API ready on http://localhost:3000");
    axum::serve(listener, billhound_api::router()).await
}
