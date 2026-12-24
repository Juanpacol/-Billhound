use std::collections::HashMap;

use async_trait::async_trait;
use aurora_dsql_sqlx_connector::pool;
use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    AnalysisInfo, Correction, Decision, FailureReason, Flag, FraudLimits, Invoice, InvoiceData,
    InvoiceId, InvoiceStatus, SupplierHistory, SupplierTaxId,
};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, Row, postgres::PgRow};
use uuid::Uuid;

use crate::rows;

const SELECT_INVOICES: &str = "
    SELECT i.*, d.outcome, d.analyst, d.note, d.decided_at
    FROM invoices i
    LEFT JOIN decisions d ON d.invoice_id = i.id";

pub struct DsqlRepository {
    pool: PgPool,
}

impl DsqlRepository {
    /// Logs in with the AWS credentials of the environment and renews the
    /// login by itself. Create it once for the whole program.
    pub async fn connect(endpoint: &str) -> Result<Self, AppError> {
        let pool = pool::connect(&crate::url(endpoint))
            .await
            .map_err(|error| AppError::Unavailable(error.to_string()))?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl InvoiceRepository for DsqlRepository {
    /// Saves only the fields of a new invoice, which has no data yet.
    async fn create(&self, invoice: &Invoice) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO invoices (id, file_name, created_at, status) VALUES ($1, $2, $3, $4)",
        )
        .bind(invoice.id.0)
        .bind(&invoice.file_name)
        .bind(invoice.created_at)
        .bind(rows::status_text(invoice.status))
        .execute(&self.pool)
        .await
        .map_err(unavailable)?;
        Ok(())
    }

    async fn get(&self, id: InvoiceId) -> Result<Invoice, AppError> {
        let mut query = QueryBuilder::new(SELECT_INVOICES);
        query.push(" WHERE i.id = ").push_bind(id.0);
        let invoices = load(&self.pool, query).await.map_err(unavailable)?;
        invoices.into_iter().next().ok_or(AppError::NotFound)
    }

    async fn list(&self, status: Option<InvoiceStatus>) -> Result<Vec<Invoice>, AppError> {
        let mut query = QueryBuilder::new(SELECT_INVOICES);
        if let Some(status) = status {
            query
                .push(" WHERE i.status = ")
                .push_bind(rows::status_text(status));
        }
        query.push(" ORDER BY i.created_at DESC LIMIT 100");
        load(&self.pool, query).await.map_err(unavailable)
    }

    async fn supplier_history(&self, _: &SupplierTaxId) -> Result<SupplierHistory, AppError> {
        Err(not_ready())
    }

    async fn save_analysis(
        &self,
        _: InvoiceId,
        _: &InvoiceData,
        _: &[Flag],
        _: &AnalysisInfo,
        _: i64,
    ) -> Result<(), AppError> {
        Err(not_ready())
    }

    async fn save_correction(
        &self,
        _: InvoiceId,
        _: &Correction,
        _: &[Flag],
        _: FraudLimits,
        _: i64,
    ) -> Result<(), AppError> {
        Err(not_ready())
    }

    async fn mark_failed(&self, _: InvoiceId, _: FailureReason) -> Result<(), AppError> {
        Err(not_ready())
    }

    async fn save_decision(&self, _: InvoiceId, _: &Decision) -> Result<(), AppError> {
        Err(not_ready())
    }
}

/// Runs a query that starts with `SELECT_INVOICES` and adds the flags and the
/// corrections. One transaction reads everything, so the parts always match.
async fn load(
    pool: &PgPool,
    mut query: QueryBuilder<Postgres>,
) -> Result<Vec<Invoice>, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let found = query.build().fetch_all(&mut *transaction).await?;
    let mut invoices: Vec<_> = found.iter().map(rows::invoice).collect::<Result<_, _>>()?;
    let ids: Vec<_> = invoices.iter().map(|invoice| invoice.id.0).collect();

    let flags = "SELECT * FROM flags WHERE invoice_id = ANY($1) ORDER BY position";
    let mut flags = by_invoice(&mut transaction, flags, &ids, rows::flag).await?;
    let corrections = "SELECT * FROM corrections WHERE invoice_id = ANY($1) ORDER BY position";
    let mut corrections = by_invoice(&mut transaction, corrections, &ids, rows::correction).await?;
    transaction.commit().await?;

    for invoice in &mut invoices {
        invoice.flags = flags.remove(&invoice.id.0).unwrap_or_default();
        invoice.corrections = corrections.remove(&invoice.id.0).unwrap_or_default();
    }
    Ok(invoices)
}

async fn by_invoice<T>(
    connection: &mut PgConnection,
    query: &'static str,
    ids: &[Uuid],
    read: fn(&PgRow) -> Result<T, sqlx::Error>,
) -> Result<HashMap<Uuid, Vec<T>>, sqlx::Error> {
    let mut found: HashMap<_, Vec<_>> = HashMap::new();
    for row in sqlx::query(query).bind(ids).fetch_all(connection).await? {
        found
            .entry(row.try_get("invoice_id")?)
            .or_default()
            .push(read(&row)?);
    }
    Ok(found)
}

fn unavailable(error: sqlx::Error) -> AppError {
    AppError::Unavailable(error.to_string())
}

/// The next steps of block 4 replace this.
fn not_ready() -> AppError {
    AppError::Unavailable("this part of the DSQL repository is not ready".into())
}
