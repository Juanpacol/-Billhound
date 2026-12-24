//! Invoice repository on Aurora DSQL.

mod migrate;
mod repository;
mod rows;

pub use migrate::migrate;
pub use repository::DsqlRepository;

fn url(endpoint: &str) -> String {
    format!("postgres://admin@{endpoint}/postgres")
}
