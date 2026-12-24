Block 4: Database

Delivers

The DSQL tables, the migrations and the real InvoiceRepository.

Owns

The folders migrations/ and infrastructure/dsql/, including a small migrate binary, and the file docs/spikes/dsql.md.

Depends on

The spike depends on nothing. The other steps need the types, the ports and check_repository from block 1.

You need AWS access to create a small test cluster. It is separate from the cluster block 7 deploys. Delete it when the block is done.

Gives others

DsqlRepository::connect(endpoint) for blocks 2 and 3. The billhound-dsql migrate binary for block 7, which runs it on each deploy.

What we know about DSQL

The AWS guide says that a transaction can hold only one schema change and cannot mix it with data changes. Indexes are created with CREATE INDEX ASYNC. The spike confirmed this on a real cluster. docs/spikes/dsql.md has the results.

There are no blocking locks. When two transactions change the same row, the later one fails on commit with code 40001 and must be tried again. The same code also appears after a schema change.

Login uses short-lived IAM tokens and connections close after one hour. The aurora-dsql-sqlx-connector crate handles the tokens. Version 0.2 is built for sqlx 0.9.

Steps

AB#284: Test sqlx and migrations on Aurora DSQL

Do this on day one, in a throwaway project outside the repo. Create a cluster, connect with the connector, create a table and an index, and make two transactions collide.

Check that sqlx migrations work. They normally take a lock that DSQL may not support, so try set_locking(false). Try one statement per file with the no-transaction option.

Commit only docs/spikes/dsql.md, under 40 lines: what worked, what failed and the versions used. If sqlx migrations fail, replace them with a short runner in the migrate binary.

AB#285: Add invoice tables and the migrate command

Add five tables. The first is suppliers, with the tax ID as key and a version number. The second is invoices, with the status, file name, failure reason, invoice data and analysis details.

The third is flags, linked to an invoice. The fourth is decisions, with the invoice ID as key, so an invoice cannot have two decisions.

The fifth is corrections, linked to an invoice, with the values before and after, the analyst and the time. Rows are only added, never changed or deleted.

Tax IDs, invoice numbers and accounts are saved with their original text. The key of suppliers is the clean tax ID, and each invoice also has it to find its supplier.

Use one schema change per file. Start it with -- no-transaction and use IF NOT EXISTS, so it can run again safely. Store amounts as bigint. Never edit a migration after it is merged. Add a new one.

AB#286: Save and list invoices in DSQL

Implement connect, create, get and list. Pass every value as a query parameter and never build SQL from text.

Step 4: Save invoice analysis safely

Implement supplier_history and save_analysis. Read the version and the past invoices in the same transaction, so they match.

Saving is one transaction: raise the supplier version if it is still the one given, move the invoice from Pending to InReview, and insert the flags. If any part fails, nothing is saved.

For a new supplier, insert the row with version 1. If it already exists, or the commit fails with 40001, return Conflict. If the invoice is not Pending, return WrongStatus.

Step 5: Save field corrections

Implement save_correction. In one transaction, check that the invoice is InReview, raise the supplier version, update the data and limits, replace the flags and add the correction row.

If the tax ID changed, the invoice moves to another supplier. Raise the version of both suppliers, and create the new one if it does not exist. On 40001, return Conflict.

Step 6: Save decisions and failures

Implement save_decision and mark_failed. The status change and the decision row go in the same transaction. On 40001, try again up to three times, then return Conflict.

Done when

check_repository passes on a real DSQL cluster, and so does a test where two invoices from one new supplier are saved at the same time. One is saved and the other gets Conflict.

The migrate command can run twice in a row without errors. The tests run it first. They write rows, so never use the address of the Billhound cluster. Tests that need the cluster are ignored by default, so other people can run the workspace tests without AWS.

```
cd app/backend
export DSQL_TEST_ENDPOINT=<your test cluster>
cargo test -p billhound-dsql -- --ignored --test-threads=1
```
