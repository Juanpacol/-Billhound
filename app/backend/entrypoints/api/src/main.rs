use std::{env, sync::Arc};

use billhound_api::{AppState, Login, router};
use billhound_dsql::DsqlRepository;
use billhound_fakes::{FakeRepository, FakeStorage};
use billhound_s3::S3Storage;
use lambda_http::Error;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Error> {
    if env::var("BILLHOUND_FAKES").as_deref() == Ok("1") {
        run_with_fakes().await
    } else {
        run_on_lambda().await
    }
}

/// The only place that uses the fixed login.
async fn run_with_fakes() -> Result<(), Error> {
    tracing_subscriber::fmt().init();
    let state = AppState {
        repository: Arc::new(FakeRepository::with_samples()),
        storage: Arc::new(FakeStorage::default()),
    };
    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("API with fakes ready on http://localhost:3000");
    axum::serve(listener, router(state, Login::Local)).await?;
    Ok(())
}

/// Lambda starts the program once and then sends it many requests, so the
/// connections are created here and shared.
async fn run_on_lambda() -> Result<(), Error> {
    tracing_subscriber::fmt().json().init();
    let endpoint = setting("DSQL_ENDPOINT")?;
    let bucket = setting("INVOICE_BUCKET")?;
    let state = AppState {
        repository: Arc::new(DsqlRepository::connect(&endpoint).await?),
        storage: Arc::new(S3Storage::connect(&bucket).await),
    };
    lambda_http::run(router(state, Login::ApiGateway)).await
}

fn setting(name: &str) -> Result<String, Error> {
    env::var(name)
        .map_err(|_| format!("set {name}, or BILLHOUND_FAKES=1 to use sample data").into())
}
