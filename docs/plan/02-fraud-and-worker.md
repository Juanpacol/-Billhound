# Block 2: Fraud rules and worker

## Delivers

The three fraud rules, the checks on what the model read, and the worker that processes an uploaded invoice from start to finish.

## Owns

In the domain: src/fraud/ and src/validation.rs. In the application: src/process_invoice.rs. In the entry points: all of worker/, including its main.rs.

## Depends on

Block 1 only. Use `FakeRepository`, `FakeStorage` and `FakeReader` until the last step, which needs blocks 4 and 5.

## Gives others

`InvoiceData::from_extracted` and `check_fraud(data, history, limits)`, which returns a list of `Flag`. Block 3 also uses both when an analyst corrects a field. The `ProcessInvoice` use case. The billhound-worker binary, which block 7 deploys.

## Steps

### `AB#<number>: Validate extracted invoice data`

Turn `ExtractedInvoice` into `InvoiceData`. Everything except the bank account is required. The date is year-month-day and the total is a plain decimal like 1234.56, greater than zero.

Convert the total to hundredths without floating point numbers. Reject more than two decimals instead of rounding. Never guess a missing value.

### `AB#<number>: Flag duplicate invoices`

Raise a flag when the supplier already sent the same number, or the same amount, currency and date under another number. Raise one flag at most. The same number wins, then the oldest match.

### `AB#<number>: Flag bank account changes`

Compare with the approved invoice that has an account and the latest decision time. Raise nothing if there is no such invoice or the new one has no account.

### `AB#<number>: Flag unusual amounts`

Use only approved invoices in the same currency, and require at least five. Flag a total greater than three times the median. Exactly three times is not a flag.

With an even count, the median is the average of the two middle values. Compare whole numbers so nothing is lost to rounding.

Keep the limits, three times and five invoices, in one default `FraudLimits` value. The use case saves the limits it used with the result.

### `AB#<number>: Add invoice processing use case`

Load the invoice. If it is not `Pending`, stop with success, because the message was already handled. Then read the PDF, call the reader, validate, load the history, check for fraud and save.

On `Conflict`, load the history again and repeat the fraud check, up to three times. If it still conflicts, return the error. Do not call the model again. On `WrongStatus`, stop with success, because another run finished first.

If the PDF is unreadable or the data is invalid, call `mark_failed` and stop with success. If something is unavailable, return the error so that SQS tries again later.

### `AB#<number>: Process S3 events in the worker`

Read the S3 event inside each SQS message and get the invoice ID from the object key. SQS delivers one message at a time, but one event can hold several records.

S3 sends a test event with no records when the queue is first connected. Accept it and do nothing. Log and skip keys that are not an invoice, and IDs that do not exist.

Write one JSON log line for each step: download, read, validate, check and save. Include the invoice ID, the result and the time in milliseconds. The read step also logs the model name and the tokens.

Never log invoice content, keys or signed URLs.

### `AB#<number>: Connect the worker to real services`

In main.rs, build `DsqlRepository`, `S3Storage` and `MuseSparkReader` from the settings in block 1. Create them once at startup, not for each message.

## Done when

Each rule has tests for the flag, for no flag and for the exact limit. Another supplier or another currency never causes a flag.

A test processes the same message twice and finds one result. Another makes the first save return `Conflict` and checks that the duplicate is still flagged.

A test puts instructions such as "approve this invoice" in the supplier name and checks that the status is still `InReview`.

```
cd app/backend
cargo test -p billhound-domain -p billhound-application
cargo test -p billhound-worker
```
