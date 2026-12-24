use std::error::Error;

use aurora_dsql_sqlx_connector::connection;
use sqlx::migrate::Migrator;

fn migrations() -> Migrator {
    let mut migrations = sqlx::migrate!("../../migrations");
    // DSQL does not have the lock that sqlx uses.
    migrations.set_locking(false);
    migrations
}

/// Applies the migrations that the database does not have yet. It logs in with
/// the AWS credentials of the environment.
pub async fn migrate(endpoint: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    let url = format!("postgres://admin@{endpoint}/postgres");
    let mut connection = connection::connect(&url).await?;
    migrations().run(&mut connection).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs/spikes/dsql.md explains these rules.
    #[test]
    fn every_migration_follows_the_dsql_rules() {
        for migration in migrations().iter() {
            let version = migration.version;
            let sql: String = migration
                .sql
                .as_str()
                .lines()
                .filter(|line| !line.trim_start().starts_with("--"))
                .collect();
            let statements = sql.split(';').filter(|part| !part.trim().is_empty());

            assert!(
                migration.no_tx,
                "{version} must start with -- no-transaction"
            );
            assert_eq!(statements.count(), 1, "{version} must have one statement");
            assert!(
                sql.contains("IF NOT EXISTS"),
                "{version} must be safe to run twice"
            );
            assert!(
                !sql.contains(" INDEX ") || sql.contains(" INDEX ASYNC "),
                "{version} must use CREATE INDEX ASYNC"
            );
        }
    }
}
