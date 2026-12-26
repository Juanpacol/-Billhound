Block 1: Foundation

Delivers

A backend that compiles, with every crate in place, the shared types and traits frozen, and fakes that let everyone else work alone. It contains no business logic.

One person does this block. Keep it to a few days, because everyone waits for it.

Owns

The workspace Cargo.toml and Cargo.lock, the rust-toolchain file, contracts, infrastructure/fakes, docs/plan and .gitignore. It also owns domain and application, except the files the README gives to blocks 2 and 3.

It creates stubs for the other backend crates. Once this block is merged, those folders belong to their owners.

Depends on

Nothing. Rust must be installed first with rustup.

Frozen domain types

InvoiceId is a random UUID. SupplierTaxId, InvoiceNumber and BankAccount are text types.

Each one keeps the original text to show, like F-101, and a clean text to compare, like F101. The clean one has no spaces or punctuation and uses upper case. Two values are equal when their clean texts are equal.

Money has minor_units (i64) and currency (three letters). InvoiceStatus is Pending, InReview, Failed, Approved or Rejected.

ExtractedInvoice is what the model read: optional text for supplier name, tax ID, invoice number, issue date, total, currency and bank account. It is not trusted yet.

InvoiceData is the checked version with real types. Only the bank account is optional.

Flag is Duplicate with the matching invoice and a reason (SameNumber or SameAmountAndDate), BankAccountChange with the previous account, or UnusualAmount with the median.

Decision has the outcome (Approved or Rejected), analyst, optional note and time. FailureReason is Unreadable or InvalidData.

Correction has the data before and after the change, the analyst and the time. An invoice keeps all its corrections in order, so the first one always shows what the model read.

ReadInfo has the model name, the prompt version and the input and output tokens. FraudLimits has the two limits of the unusual amount rule. AnalysisInfo joins both, so any flag can be explained later.

Invoice joins these: id, file name, created time, status, and the optional data, flags, analysis details, failure and decision, plus the list of corrections.

SupplierHistory has a version and a list of PastInvoice, oldest first: id, data, status and decision time. A new supplier has version 0 and an empty list.

Frozen ports

They live in application/src/ports.rs, use async-trait and are passed as shared trait objects (Arc and dyn). All of them return AppError: NotFound, WrongStatus, Conflict, Unreadable or Unavailable.

InvoiceRepository has create, get, list, supplier_history, save_analysis, save_correction, mark_failed and save_decision.

save_analysis takes the invoice ID, data, flags, AnalysisInfo and history version. It returns Conflict if the supplier version changed since it was read, and WrongStatus if the invoice is not Pending.

The version matters when two copies of an invoice arrive together. Without it, neither would see the other and no flag would be raised.

save_correction takes the invoice ID, the Correction, the new flags, the FraudLimits used and the history version. It returns Conflict like save_analysis, and WrongStatus if the invoice is not InReview.

It also returns Conflict if the data before the change is no longer the current one. This stops two analysts from overwriting each other.

mark_failed needs a Pending invoice and save_decision needs an InReview one. Otherwise both return WrongStatus.

InvoiceStorage has upload_url, download_url and read_pdf. InvoiceReader has read, which takes PDF bytes and returns an ExtractedInvoice and its ReadInfo.

Frozen HTTP API

POST /invoices takes a file name and returns 201 with the ID and an upload URL. The browser then sends the PDF there with PUT and content type application/pdf.

GET /invoices returns the newest 100 invoices, with an optional status filter. GET /invoices/{id} returns the full detail, with a short-lived PDF link.

POST /invoices/{id}/decision takes the outcome, the invoice data the analyst saw and an optional note. It returns the updated detail.

POST /invoices/{id}/corrections takes all the invoice fields twice, as the analyst saw them and with their final values. It returns the updated detail with the new flags.

The types are CreateInvoiceRequest, CreateInvoiceResponse, InvoiceList, InvoiceSummary, InvoiceDetail, FlagDto, CorrectionRequest, CorrectionDto, DecisionRequest and ErrorBody.

ErrorBody holds only a code, which the web app translates: invalid_request, unauthorized, not_found, wrong_status, conflict or unavailable.

Frozen message and settings

The queue message is the standard S3 event. The object key is invoices/INVOICE_ID.pdf.

The backend settings are BILLHOUND_FAKES, DSQL_ENDPOINT, INVOICE_BUCKET and MUSE_SPARK_KEY_PARAM. The last one is the name of the SSM parameter, not the key.

The adapters are DsqlRepository::connect(endpoint), S3Storage::connect(bucket) and MuseSparkReader::connect(key_param). Stubs return Unavailable until their owners fill them in.

Steps

AB#265: Add backend workspace and crate stubs

Create the Cargo workspace and all crates: domain, application, contracts, fakes, dsql, s3, muse_spark, api and worker. Name them with the billhound prefix, like billhound-domain. Add an empty file for each path the README gives to blocks 2 and 3.

AB#266: Define domain types and application ports

Add the types, traits and error above. Test how the text types clean their input.

AB#267: Define API contracts and OpenAPI file

Add the HTTP types and the five routes as stubs that return 501, described with utoipa. Add an openapi binary to the api crate and commit its output as contracts/openapi.json.

AB#268: Add in-memory fakes

Add FakeRepository, FakeStorage and FakeReader. The repository starts empty, or with sample invoices in every status when created with with_samples. The reader returns whatever the test sets.

Add check_repository, a function that tests any InvoiceRepository against the rules above. Block 4 runs the same function on DSQL, so the fake and the real one behave alike.

Done when

These commands pass on a clean clone, and the owners of the other blocks have reviewed the types, ports and OpenAPI file.

```
cd app/backend
cargo test --workspace
cargo run -p billhound-api --bin openapi
```
