use std::collections::HashMap;

use async_trait::async_trait;
use aurora_dsql_sqlx_connector::pool;
use billhound_application::{AppError, ports::InvoiceRepository};
use billhound_domain::{
    AnalysisInfo, Correction, Decision, FailureReason, Flag, FraudLimits, Invoice, InvoiceData,
    InvoiceId, InvoiceStatus, Outcome, SupplierHistory, SupplierTaxId,
};
use sqlx::{PgConnection, PgPool, Postgres, QueryBuilder, Row, postgres::PgRow};
use uuid::Uuid;

use crate::rows;

const SELECT_INVOICES: &str = "
    SELECT i.*, d.outcome, d.analyst, d.note, d.decided_at
    FROM invoices i
    LEFT JOIN decisions d ON d.invoice_id = i.id";

/// A decision or a failure does not depend on the history, so after a conflict
/// the repository can try again by itself. If the data changed, trying again
/// gives the same conflict.
const MAX_REPEATS: u32 = 3;

pub struct DsqlRepository {
    pool: PgPool,
}

impl DsqlRepository {
    /// Logs in with the AWS credentials of the environment and renews the
    /// login by itself. Create it once for the whole program.
    pub async fn connect(endpoint: &str) -> Result<Self, AppError> {
        // Lambda pauses the program between requests, and the task that renews
        // the login pauses too. One hour is longer than a usual pause.
        let url = format!("{}?tokenDurationSecs=3600", crate::url(endpoint));
        let pool = pool::connect(&url)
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

    async fn supplier_history(&self, tax_id: &SupplierTaxId) -> Result<SupplierHistory, AppError> {
        load_history(&self.pool, tax_id).await.map_err(unavailable)
    }

    async fn save_analysis(
        &self,
        id: InvoiceId,
        data: &InvoiceData,
        flags: &[Flag],
        analysis: &AnalysisInfo,
        history_version: i64,
    ) -> Result<(), AppError> {
        // Without a commit, dropping the transaction undoes everything.
        let mut transaction = self.pool.begin().await.map_err(save_error)?;
        expect_status(&mut transaction, id, InvoiceStatus::Pending).await?;
        raise_version(&mut transaction, &data.supplier_tax_id, history_version).await?;
        update_data(&mut transaction, id, data, analysis.limits)
            .await
            .map_err(save_error)?;
        sqlx::query(
            "UPDATE invoices SET status = 'in_review', model = $2, prompt_version = $3,
                input_tokens = $4, output_tokens = $5
            WHERE id = $1",
        )
        .bind(id.0)
        .bind(&analysis.read.model)
        .bind(&analysis.read.prompt_version)
        .bind(i64::from(analysis.read.input_tokens))
        .bind(i64::from(analysis.read.output_tokens))
        .execute(&mut *transaction)
        .await
        .map_err(save_error)?;
        insert_flags(&mut transaction, id, flags)
            .await
            .map_err(save_error)?;
        transaction.commit().await.map_err(save_error)
    }

    async fn save_correction(
        &self,
        id: InvoiceId,
        correction: &Correction,
        flags: &[Flag],
        limits: FraudLimits,
        history_version: i64,
    ) -> Result<(), AppError> {
        let Correction { before, after, .. } = correction;
        let mut transaction = self.pool.begin().await.map_err(save_error)?;
        expect_status(&mut transaction, id, InvoiceStatus::InReview).await?;
        expect_data(&mut transaction, id, before).await?;
        raise_version(&mut transaction, &after.supplier_tax_id, history_version).await?;
        if before.supplier_tax_id != after.supplier_tax_id {
            // The old supplier loses an invoice, so its history changes too.
            sqlx::query("UPDATE suppliers SET version = version + 1 WHERE tax_id = $1")
                .bind(before.supplier_tax_id.clean())
                .execute(&mut *transaction)
                .await
                .map_err(save_error)?;
        }
        update_data(&mut transaction, id, after, limits)
            .await
            .map_err(save_error)?;
        sqlx::query("DELETE FROM flags WHERE invoice_id = $1")
            .bind(id.0)
            .execute(&mut *transaction)
            .await
            .map_err(save_error)?;
        insert_flags(&mut transaction, id, flags)
            .await
            .map_err(save_error)?;
        insert_correction(&mut transaction, id, correction)
            .await
            .map_err(save_error)?;
        transaction.commit().await.map_err(save_error)
    }

    async fn mark_failed(&self, id: InvoiceId, reason: FailureReason) -> Result<(), AppError> {
        let mut repeats = 0;
        loop {
            match try_mark_failed(&self.pool, id, reason).await {
                Err(AppError::Conflict) if repeats < MAX_REPEATS => repeats += 1,
                result => return result,
            }
        }
    }

    async fn save_decision(
        &self,
        id: InvoiceId,
        seen: &InvoiceData,
        decision: &Decision,
    ) -> Result<(), AppError> {
        let mut repeats = 0;
        loop {
            match try_save_decision(&self.pool, id, seen, decision).await {
                Err(AppError::Conflict) if repeats < MAX_REPEATS => repeats += 1,
                result => return result,
            }
        }
    }
}

async fn try_mark_failed(
    pool: &PgPool,
    id: InvoiceId,
    reason: FailureReason,
) -> Result<(), AppError> {
    let mut transaction = pool.begin().await.map_err(save_error)?;
    expect_status(&mut transaction, id, InvoiceStatus::Pending).await?;
    sqlx::query("UPDATE invoices SET status = 'failed', failure = $2 WHERE id = $1")
        .bind(id.0)
        .bind(rows::failure_text(reason))
        .execute(&mut *transaction)
        .await
        .map_err(save_error)?;
    transaction.commit().await.map_err(save_error)
}

async fn try_save_decision(
    pool: &PgPool,
    id: InvoiceId,
    seen: &InvoiceData,
    decision: &Decision,
) -> Result<(), AppError> {
    let status = rows::status_text(match decision.outcome {
        Outcome::Approved => InvoiceStatus::Approved,
        Outcome::Rejected => InvoiceStatus::Rejected,
    });
    let mut transaction = pool.begin().await.map_err(save_error)?;
    expect_status(&mut transaction, id, InvoiceStatus::InReview).await?;
    expect_data(&mut transaction, id, seen).await?;
    sqlx::query("UPDATE invoices SET status = $2 WHERE id = $1")
        .bind(id.0)
        .bind(status)
        .execute(&mut *transaction)
        .await
        .map_err(save_error)?;
    // An outcome has the same text as its status.
    sqlx::query(
        "INSERT INTO decisions (invoice_id, outcome, analyst, note, decided_at)
        VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id.0)
    .bind(status)
    .bind(&decision.analyst)
    .bind(&decision.note)
    .bind(decision.decided_at)
    .execute(&mut *transaction)
    .await
    .map_err(save_error)?;
    transaction.commit().await.map_err(save_error)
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

/// One transaction reads both parts, so the version matches the invoices.
async fn load_history(
    pool: &PgPool,
    tax_id: &SupplierTaxId,
) -> Result<SupplierHistory, sqlx::Error> {
    let mut transaction = pool.begin().await?;
    let version = sqlx::query_scalar("SELECT version FROM suppliers WHERE tax_id = $1")
        .bind(tax_id.clean())
        .fetch_optional(&mut *transaction)
        .await?;
    let mut query = QueryBuilder::new(SELECT_INVOICES);
    query
        .push(" WHERE i.supplier_id = ")
        .push_bind(tax_id.clean())
        .push(" ORDER BY i.created_at");
    let found = query.build().fetch_all(&mut *transaction).await?;
    transaction.commit().await?;
    Ok(SupplierHistory {
        version: version.unwrap_or(0),
        invoices: found
            .iter()
            .map(rows::past_invoice)
            .collect::<Result<_, _>>()?,
    })
}

/// If another transaction changes the status later, our commit fails, because
/// both change the same row.
async fn expect_status(
    connection: &mut PgConnection,
    id: InvoiceId,
    expected: InvoiceStatus,
) -> Result<(), AppError> {
    let status: Option<String> = sqlx::query_scalar("SELECT status FROM invoices WHERE id = $1")
        .bind(id.0)
        .fetch_optional(connection)
        .await
        .map_err(save_error)?;
    match status {
        None => Err(AppError::NotFound),
        Some(status) if status == rows::status_text(expected) => Ok(()),
        Some(_) => Err(AppError::WrongStatus),
    }
}

/// Returns `Conflict` if the invoice no longer has this data.
async fn expect_data(
    connection: &mut PgConnection,
    id: InvoiceId,
    expected: &InvoiceData,
) -> Result<(), AppError> {
    let row = sqlx::query("SELECT * FROM invoices WHERE id = $1")
        .bind(id.0)
        .fetch_one(connection)
        .await
        .map_err(save_error)?;
    match rows::data(&row, "").map_err(save_error)? {
        Some(current) if current == *expected => Ok(()),
        _ => Err(AppError::Conflict),
    }
}

async fn update_data(
    connection: &mut PgConnection,
    id: InvoiceId,
    data: &InvoiceData,
    limits: FraudLimits,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE invoices SET supplier_id = $2, supplier_name = $3, supplier_tax_id = $4,
            invoice_number = $5, issue_date = $6, total_minor_units = $7, currency = $8,
            bank_account = $9, times_median = $10, min_approved_invoices = $11
        WHERE id = $1",
    )
    .bind(id.0)
    .bind(data.supplier_tax_id.clean())
    .bind(&data.supplier_name)
    .bind(data.supplier_tax_id.original())
    .bind(data.invoice_number.original())
    .bind(data.issue_date)
    .bind(data.total.minor_units)
    .bind(data.total.currency.as_str())
    .bind(data.bank_account.as_ref().map(|account| account.original()))
    .bind(i64::from(limits.times_median))
    .bind(i64::from(limits.min_approved_invoices))
    .execute(connection)
    .await?;
    Ok(())
}

async fn insert_correction(
    connection: &mut PgConnection,
    id: InvoiceId,
    correction: &Correction,
) -> Result<(), sqlx::Error> {
    let mut query = QueryBuilder::new(
        "INSERT INTO corrections (invoice_id, position, analyst, corrected_at,
            before_supplier_name, before_supplier_tax_id, before_invoice_number,
            before_issue_date, before_total_minor_units, before_currency, before_bank_account,
            after_supplier_name, after_supplier_tax_id, after_invoice_number,
            after_issue_date, after_total_minor_units, after_currency, after_bank_account)
        VALUES (",
    );
    query
        .push_bind(id.0)
        .push(", (SELECT count(*) FROM corrections WHERE invoice_id = ")
        .push_bind(id.0)
        .push("), ")
        .push_bind(&correction.analyst)
        .push(", ")
        .push_bind(correction.corrected_at);
    for data in [&correction.before, &correction.after] {
        query
            .push(", ")
            .push_bind(&data.supplier_name)
            .push(", ")
            .push_bind(data.supplier_tax_id.original())
            .push(", ")
            .push_bind(data.invoice_number.original())
            .push(", ")
            .push_bind(data.issue_date)
            .push(", ")
            .push_bind(data.total.minor_units)
            .push(", ")
            .push_bind(data.total.currency.as_str())
            .push(", ")
            .push_bind(data.bank_account.as_ref().map(|account| account.original()));
    }
    query.push(")").build().execute(connection).await?;
    Ok(())
}

/// Raises the version of a supplier only if it is still the expected one. This
/// is what makes two invoices of a supplier collide. Version 0 is a new
/// supplier.
async fn raise_version(
    connection: &mut PgConnection,
    tax_id: &SupplierTaxId,
    expected: i64,
) -> Result<(), AppError> {
    let query = if expected == 0 {
        sqlx::query("INSERT INTO suppliers VALUES ($1, 1) ON CONFLICT DO NOTHING")
            .bind(tax_id.clean())
    } else {
        sqlx::query("UPDATE suppliers SET version = version + 1 WHERE tax_id = $1 AND version = $2")
            .bind(tax_id.clean())
            .bind(expected)
    };
    let result = query.execute(connection).await.map_err(save_error)?;
    match result.rows_affected() {
        0 => Err(AppError::Conflict),
        _ => Ok(()),
    }
}

async fn insert_flags(
    connection: &mut PgConnection,
    id: InvoiceId,
    flags: &[Flag],
) -> Result<(), sqlx::Error> {
    for (position, flag) in (0_i64..).zip(flags) {
        let query = match flag {
            Flag::Duplicate {
                matching_invoice,
                reason,
            } => sqlx::query(
                "INSERT INTO flags (invoice_id, position, kind, matching_invoice_id, duplicate_reason)
                VALUES ($1, $2, 'duplicate', $3, $4)",
            )
            .bind(id.0)
            .bind(position)
            .bind(matching_invoice.0)
            .bind(rows::reason_text(*reason)),
            Flag::BankAccountChange { previous_account } => sqlx::query(
                "INSERT INTO flags (invoice_id, position, kind, previous_account)
                VALUES ($1, $2, 'bank_account_change', $3)",
            )
            .bind(id.0)
            .bind(position)
            .bind(previous_account.original()),
            Flag::UnusualAmount { median } => sqlx::query(
                "INSERT INTO flags (invoice_id, position, kind, median_minor_units, median_currency)
                VALUES ($1, $2, 'unusual_amount', $3, $4)",
            )
            .bind(id.0)
            .bind(position)
            .bind(median.minor_units)
            .bind(median.currency.as_str()),
        };
        query.execute(&mut *connection).await?;
    }
    Ok(())
}

/// DSQL answers 40001 when another transaction changed the same rows first.
fn save_error(error: sqlx::Error) -> AppError {
    let code = error.as_database_error().and_then(|error| error.code());
    if code.as_deref() == Some("40001") {
        AppError::Conflict
    } else {
        unavailable(error)
    }
}

fn unavailable(error: sqlx::Error) -> AppError {
    AppError::Unavailable(error.to_string())
}
