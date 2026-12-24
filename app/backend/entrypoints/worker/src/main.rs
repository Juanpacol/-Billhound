use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt().json().init();
    Err("the real services are not connected yet".into())
}
