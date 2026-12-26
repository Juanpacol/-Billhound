Block 3: API

Delivers

The HTTP API that the web app calls: create an upload, list invoices, see one invoice, correct a misread field and record a decision.

Owns

In the entry points: all of api/, including its main.rs and the openapi binary. In the application: src/create_invoice.rs, src/list_invoices.rs, src/get_invoice.rs, src/decide_invoice.rs and src/correct_invoice.rs.

It does not own contracts. The HTTP types and openapi.json stay with block 1.

Depends on

Block 1. Use FakeRepository and FakeStorage until the last step, which needs blocks 4 and 5. The correction step also needs the validation and fraud rules from block 2.

Gives others

The five endpoints frozen in block 1, for block 6. The billhound-api binary, which block 7 deploys. The use cases CreateInvoice, ListInvoices, GetInvoice, DecideInvoice and CorrectInvoice.

Steps

AB#270: Run the API locally with fakes

When BILLHOUND_FAKES is 1, main.rs serves the axum app on port 3000 with the fakes. Without it, the API refuses to start until the last step connects the real services.

Turn each AppError into a status and an ErrorBody in one place: 404 for NotFound, 409 for WrongStatus and Conflict, and 503 for Unavailable. An unexpected error is also 503. Log the detail but do not send it.

AB#271: List invoices and show invoice details

Add ListInvoices and GetInvoice with their two routes. Convert domain types to HTTP types inside the api crate, so the domain never knows about HTTP.

Include the PDF link only when the file has arrived, which means any status except Pending.

AB#273: Create an invoice upload

Save the invoice as Pending first, then return the signed URL. The ID comes from the server and is the only part of the object key that changes. The file name is only for display.

Reject an empty file name or one over 200 characters with 400 and invalid_request.

AB#274: Identify the analyst from the login

API Gateway checks the Cognito token before calling the API. Read the username from the access token claims in the request context. If it is missing, return 401.

With fakes, use the fixed name local-analyst. That path must only exist when BILLHOUND_FAKES is 1. Never take the analyst name from the request body.

AB#275: Record the analyst decision

Add DecideInvoice. It builds the Decision with the outcome, analyst, note and current time, then calls save_decision. Limit the note to 1000 characters.

Only an InReview invoice accepts a decision. A second decision returns 409 with wrong_status, even when it is the same as the first.

AB#293: Reject a decision on outdated invoice data

A decision also sends the invoice data the analyst saw. If a correction changed it, return 409 with conflict and save nothing, so nobody approves a change they did not see.

AB#283: Correct a misread invoice field

Add CorrectInvoice. Check the new values with the same validation the worker uses, and return 400 with invalid_request if they are wrong. Then load the supplier history without this invoice, check for fraud again and save.

First compare the values the analyst saw with the current ones, and return 409 with conflict if they differ. On Conflict when saving, load the invoice and the history and check again, up to three times.

The analyst comes from the login, as in a decision. Only an InReview invoice accepts a correction. The model is not called again.

AB#292: Connect the API to real services

Without BILLHOUND_FAKES, run the same router on Lambda through lambda_http. In main.rs, build DsqlRepository and S3Storage from the settings in block 1. Create them once at startup. The API never needs the Muse Spark key.

Done when

Tests call the router directly and cover each route, each error code, a missing login, two decisions on the same invoice and a correction after a decision. Another test corrects a bank account and checks that its flag changes.

A test generates the OpenAPI document and compares it with contracts/openapi.json, so the code cannot drift from the contract.

This works on a laptop without AWS.

```
cd app/backend
cargo test -p billhound-api
BILLHOUND_FAKES=1 cargo run -p billhound-api --bin billhound-api
curl http://localhost:3000/invoices
```

The upload URL from FakeStorage leads nowhere. Test real uploads after the last step.
