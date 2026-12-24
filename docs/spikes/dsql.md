Aurora DSQL spike

We tested on 24 December 2026 with sqlx 0.9.1 and aurora-dsql-sqlx-connector 0.2.3, on a throwaway cluster in us-east-1 that is now deleted. DSQL says it is PostgreSQL 16. The answer is yes, we can build on it.

Migrations

The sqlx migrations work with two changes. Call set_locking(false), because DSQL has no pg_advisory_lock. Start each file with the line -- no-transaction, because DSQL does not accept a schema change and data in the same transaction.

Each file holds one statement. Two schema changes in one file fail.

The schema change and the record of it are saved separately. If the run stops between both, the next run repeats the file. So write CREATE TABLE IF NOT EXISTS and CREATE INDEX ASYNC IF NOT EXISTS.

Indexes

Only CREATE INDEX ASYNC works. It returns a job ID at once, and the index is built later. On an almost empty table it took about 15 seconds. CALL sys.wait_for_job waits for it.

Tables

These work: UUID, TIMESTAMPTZ, DATE, BIGINT and JSONB columns, CHECK, UNIQUE and foreign keys. DSQL does enforce the foreign keys. Identity columns need an explicit cache size, but we use UUIDs.

Two changes at the same time

Nobody waits. Both transactions accept the update, and the second one fails on commit with code 40001. Two inserts of the same new key do the same. If the key was saved before, the insert fails with 23505.

An update with the old version number changes zero rows and gives no error. The code must check the row count.

Reading a row does not protect it. If another transaction changes that row, ours still commits. SELECT FOR UPDATE makes the commit fail with 40001. Reads in one transaction always see the same data.

A schema change during an open transaction also gave 40001, ten times out of ten. The message has OC001 for a schema change and OC000 for a data conflict.

Not tested

We did not test the one-hour connection limit, a token refresh or the speed from Lambda.
