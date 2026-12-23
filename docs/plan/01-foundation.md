# Block 1: Foundation

## Delivers

A backend that compiles, with every crate in place, the shared types and traits frozen, and fakes that let everyone else work alone. It contains no business logic.

One person does this block. Keep it to a few days, because everyone waits for it.

## Owns

The workspace Cargo.toml and Cargo.lock, the rust-toolchain file, contracts, infrastructure/fakes, docs/plan and .gitignore. It also owns domain and application, except the files the README gives to blocks 2 and 3.

It creates stubs for the other backend crates. Once this block is merged, those folders belong to their owners.

## Depends on

Nothing. Rust must be installed first with rustup.

## Frozen domain types

`InvoiceId` is a random UUID. `SupplierTaxId`, `InvoiceNumber` and `BankAccount` are text types that remove spaces and punctuation and use upper case when created, so comparing them is safe.

`Money` has `minor_units` (i64) and `currency` (three letters). `InvoiceStatus` is `Pending`, `InReview`, `Failed`, `Approved` or `Rejected`.

`ExtractedInvoice` is what the model read: optional text for supplier name, tax ID, invoice number, issue date, total, currency and bank account. It is not trusted yet.

`InvoiceData` is the checked version with real types. Only the bank account is optional.

`Flag` is `Duplicate` with the matching invoice and a reason (`SameNumber` or `SameAmountAndDate`), `BankAccountChange` with the previous account, or `UnusualAmount` with the median.

`Decision` has the outcome (`Approved` or `Rejected`), analyst, optional note and time. `FailureReason` is `Unreadable` or `InvalidData`.

`Invoice` joins these: id, file name, created time, status, and the optional data, flags, failure and decision.

`SupplierHistory` has a `version` and a list of `PastInvoice`: id, data, status and decision time. A new supplier has version 0 and an empty list.

## Frozen ports

They live in application/src/ports.rs, use async-trait and are passed as `Arc<dyn Trait>`. All of them return `AppError`: `NotFound`, `WrongStatus`, `Conflict`, `Unreadable` or `Unavailable`.

`InvoiceRepository` has `create`, `get`, `list`, `supplier_history`, `save_analysis`, `mark_failed` and `save_decision`.

`save_analysis` takes the invoice ID, data, flags and history version. It returns `Conflict` if the supplier version changed since it was read, and `WrongStatus` if the invoice is not `Pending`.

The version matters when two copies of an invoice arrive together. Without it, neither would see the other and no flag would be raised.

`mark_failed` needs a `Pending` invoice and `save_decision` needs an `InReview` one. Otherwise both return `WrongStatus`.

`InvoiceStorage` has `upload_url`, `download_url` and `read_pdf`. `InvoiceReader` has `read`, which takes PDF bytes and returns an `ExtractedInvoice`.

## Frozen HTTP API

`POST /invoices` takes a file name and returns 201 with the ID and an upload URL. The browser then sends the PDF there with PUT and content type application/pdf.

`GET /invoices` returns the newest 100 invoices, with an optional status filter. `GET /invoices/{id}` returns the full detail, with a short-lived PDF link.

`POST /invoices/{id}/decision` takes the outcome and an optional note, and returns the updated detail.

The types are `CreateInvoiceRequest`, `CreateInvoiceResponse`, `InvoiceList`, `InvoiceSummary`, `InvoiceDetail`, `FlagDto`, `DecisionRequest` and `ErrorBody`.

`ErrorBody` holds only a code, which the web app translates: `invalid_request`, `unauthorized`, `not_found`, `wrong_status` or `unavailable`.

## Frozen message and settings

The queue message is the standard S3 event. The object key is `invoices/<invoice id>.pdf`.

The backend settings are `BILLHOUND_FAKES`, `DSQL_ENDPOINT`, `INVOICE_BUCKET` and `MUSE_SPARK_KEY_PARAM`. The last one is the name of the SSM parameter, not the key.

The adapters are `DsqlRepository::connect(endpoint)`, `S3Storage::connect(bucket)` and `MuseSparkReader::connect(key_param)`. Stubs return `Unavailable` until their owners fill them in.

## Steps

### `AB#<number>: Add backend workspace and crate stubs`

Create the Cargo workspace and all crates: domain, application, contracts, fakes, dsql, s3, muse_spark, api and worker. Name them with the billhound prefix, like billhound-domain. Add an empty file for each path the README gives to blocks 2 and 3.

### `AB#<number>: Define domain types and application ports`

Add the types, traits and error above. Test how the text types clean their input.

### `AB#<number>: Define API contracts and OpenAPI file`

Add the HTTP types and the four routes as stubs that return 501, described with utoipa. Add an openapi binary to the api crate and commit its output as contracts/openapi.json.

### `AB#<number>: Add in-memory fakes`

Add `FakeRepository`, `FakeStorage` and `FakeReader`. The repository starts with sample invoices in every status. The reader returns whatever the test sets.

Add `check_repository`, a function that tests any `InvoiceRepository` against the rules above. Block 4 runs the same function on DSQL, so the fake and the real one behave alike.

## Done when

These commands pass on a clean clone, and the owners of the other blocks have reviewed the types, ports and OpenAPI file.

```
cd app/backend
cargo test --workspace
cargo run -p billhound-api --bin openapi
```
