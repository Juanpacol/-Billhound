use std::{env, error::Error, sync::Arc};

use billhound_api::{AppState, Login};
use billhound_fakes::{FakeRepository, FakeStorage};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt().init();

    if env::var("BILLHOUND_FAKES").as_deref() != Ok("1") {
        return Err("the real services are not connected yet, so set BILLHOUND_FAKES=1".into());
    }

    let state = AppState {
        repository: Arc::new(FakeRepository::with_samples()),
        storage: Arc::new(FakeStorage::default()),
    };
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("API with fakes ready on http://localhost:3000");
    axum::serve(listener, billhound_api::router(state, Login::Local)).await?;
    Ok(())
}
