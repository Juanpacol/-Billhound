use std::{env, error::Error};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let endpoint = env::var("DSQL_ENDPOINT").map_err(|_| "set DSQL_ENDPOINT")?;
    billhound_dsql::migrate(&endpoint).await?;
    println!("The database is up to date.");
    Ok(())
}
