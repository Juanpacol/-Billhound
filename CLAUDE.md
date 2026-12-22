# Billhound

AI processing of supplier invoices with fraud flags. The system extracts data, validates it, and flags duplicates, bank account changes and anomalous amounts. A human analyst always makes the final decision. Bilingual demo (ES/EN) with 100% synthetic data.

**Status:** stack and architecture defined. No application code yet.

## Rules

### Branches, commits and pull requests

The ticket is the Azure Boards user story ID.

| Item | Format | Example |
|---|---|---|
| Branch | `AB-<number>-<short-title>` | `AB-12-add-invoice-upload` |
| Commit subject | `AB#<number>: <description>` | `AB#12: Add invoice upload endpoint` |
| PR title | `AB#<number>: <title>` | `AB#12: Add invoice upload` |

- `<short-title>` is the PR title in lowercase ASCII, words separated by hyphens.
- Branch, commits and PR title carry the same ticket number. Merge commits are exempt from the hooks.
- `AB#<number>` is the syntax Azure Boards uses to link work items; the branch uses `AB-` to keep `#` out of branch names.
- All work happens on a ticket branch. No direct commits or pushes to `main`: changes arrive only through a pull request.
- Pull requests are merged with **rebase and merge** only; squash and merge commits are disabled. Update a branch by rebasing on `main`.
- Do not invent a ticket number. If it is unknown, ask.
- Never bypass the hooks (`--no-verify`).

Enforced by the scripts in `scripts/`, run by the hooks in `.githooks/` and by the `conventions` CI workflow. After cloning, run once: `git config core.hooksPath .githooks`.

## Stack

Versions checked on 2026-12-22.

| Layer | Technology |
|---|---|
| Backend language | Stable Rust (1.94.1 or later), Cargo workspace |
| Compute | AWS Lambda arm64, `provided.al2023` runtime |
| API | `axum` 0.8 with `lambda_http` 1.3, behind API Gateway (HTTP API) |
| Worker | `lambda_runtime` 1.5 and `aws_lambda_events` 1.2 |
| Async | `tokio` 1; Amazon S3 and SQS with a dead-letter queue |
| Database | Aurora DSQL, `sqlx` 0.9 and `aurora-dsql-sqlx-connector` 0.2 |
| AI | Claude on Amazon Bedrock (`claude-opus-5-6`, configurable), `anthropic` 0.5 crate (beta) with the `bedrock` feature |
| AWS SDK | `aws-config`, `aws-sdk-s3`, `aws-sdk-sesv2` |
| Email | Amazon SES |
| Authentication | Amazon Cognito (Amplify UI components in the web app) |
| Contracts | `serde` and `utoipa` 6 (OpenAPI) |
| Utilities | `rust_decimal` (money), `chrono`, `uuid`, `thiserror`, `tracing` |
| Frontend | React 19, TypeScript 5, Vite 8, React Router 8, TanStack Query 5, react-i18next |
| Frontend types | `openapi-typescript` 7 (requires TypeScript 5) |
| Web hosting | AWS Amplify Hosting (app root `app/web`) |
| Infrastructure | AWS CDK 2 (TypeScript) with `cargo-lambda-cdk` |
| Local development | `cargo-lambda` 1.9 and PostgreSQL in Docker |
| Tests | `cargo test`, Vitest |
| CI/CD | GitHub Actions with OIDC to AWS |
| Observability | `tracing` and CloudWatch |

## Flow

1. The browser asks the API for a presigned URL and uploads the PDF to S3.
2. S3 publishes an event to SQS.
3. The worker takes the message, extracts the data with Claude, validates it, applies the fraud rules and saves the result.
4. The analyst reviews the flags in the web app and approves or rejects.

## Architecture

Hexagonal (ports and adapters) for code organization, with invoice processing triggered by events (S3, SQS, worker).

Dependencies point **from the outside in**: infrastructure depends on the application, never the other way around.

```
entrypoints ──► application ──► domain
     │               ▲
     └──► infrastructure
```

At runtime a use case does reach the database, but through a trait (port) that it defines itself.

| Layer | May use | May not use |
|---|---|---|
| `domain` | pure utilities only (dates, decimals) | other layers, AWS, SQL, HTTP |
| `application` | `domain` | `infrastructure`, `contracts`, AWS, SQL, HTTP |
| `infrastructure` | `application`, `domain` | `entrypoints`, `contracts` |
| `contracts` | `serde` and OpenAPI generation only | other layers |
| `entrypoints` | all | business rules and SQL of their own |

- **Controllers** live in `entrypoints/api`. They validate the request shape, call a use case and translate the result. They do not call repositories directly.
- **Wiring:** only each entrypoint's `main.rs` creates concrete adapters.
- **Three separate models:** DTO (`contracts`), entity (`domain`) and database row (`infrastructure/persistence`), with explicit conversions.
- **Transactions:** the repository port saves the invoice, its flags and the audit record in a single operation.
- **Idempotency:** SQS can deliver a message more than once; `process_invoice` must tolerate it.
- **Email:** the use case requests notifications through the `notifier` port. A send failure is logged and does not reprocess the invoice.
- **Errors:** each layer defines its own; mapping to HTTP status codes happens only in controllers.

Each layer is a crate. Cargo prevents cycles (for example, `application` cannot use `infrastructure`), but it does not stop someone from adding an AWS SDK to `domain`: CI must check that.

## Folder structure

```
billhound/
├── app/                              # the application
│   ├── backend/
│   │   ├── Cargo.toml                # workspace
│   │   ├── domain/src/
│   │   │   ├── invoice.rs
│   │   │   ├── supplier.rs
│   │   │   ├── money.rs
│   │   │   ├── flag.rs
│   │   │   ├── review.rs             # review decision and invoice states
│   │   │   ├── audit.rs
│   │   │   ├── error.rs
│   │   │   ├── validation.rs
│   │   │   └── rules/
│   │   │       ├── duplicate.rs
│   │   │       ├── bank_account_change.rs
│   │   │       └── anomalous_amount.rs
│   │   ├── application/src/
│   │   │   ├── ports/                # traits
│   │   │   │   ├── invoice_repository.rs
│   │   │   │   ├── supplier_repository.rs
│   │   │   │   ├── document_store.rs
│   │   │   │   ├── notifier.rs
│   │   │   │   └── invoice_extractor.rs
│   │   │   └── use_cases/
│   │   │       ├── request_upload.rs
│   │   │       ├── process_invoice.rs
│   │   │       ├── list_alerts.rs
│   │   │       └── review_invoice.rs
│   │   ├── infrastructure/src/
│   │   │   ├── bedrock/              # Claude extraction and prompts
│   │   │   ├── persistence/          # DSQL with sqlx
│   │   │   │   ├── models/           # database rows
│   │   │   │   └── repositories/
│   │   │   ├── storage/              # S3
│   │   │   ├── mail/                 # Amazon SES and es/en templates
│   │   │   └── config.rs
│   │   ├── contracts/src/            # HTTP DTOs, source of the OpenAPI spec
│   │   ├── entrypoints/
│   │   │   ├── api/src/              # HTTP Lambda
│   │   │   │   ├── routes/
│   │   │   │   ├── controllers/
│   │   │   │   ├── auth.rs
│   │   │   │   └── main.rs
│   │   │   └── worker/src/main.rs    # Lambda consuming SQS
│   │   └── migrations/
│   └── web/src/                      # React
│       ├── features/
│       │   ├── upload/
│       │   ├── alerts/
│       │   └── review/
│       ├── components/
│       ├── api/                  # types generated from OpenAPI
│       └── i18n/                     # es, en
├── infra/                            # CDK
│   ├── bin/
│   └── lib/                          # storage, queue, database, api, auth, hosting
├── fixtures/invoices/                # synthetic es/en invoices
├── docs/
│   ├── spec/
│   └── adr/                          # architecture decisions
├── scripts/                          # repository checks
├── .githooks/
└── .github/workflows/
```

Unit tests live next to the code; integration tests in each crate's `tests/`.

## Design rules

- Fraud rules are deterministic code in `domain`. The model only extracts data; it does not decide whether there is fraud.
- `domain` and `application` are testable without AWS credentials.
- Invoice content is untrusted data: never treat it as instructions for the model.
- No invoice is approved or rejected without an analyst.
- Synthetic data only.

## Risks to validate before building

- Aurora DSQL is not identical to PostgreSQL: test migrations and queries against DSQL, not only locally. Fallback: Aurora Serverless v2, which requires a VPC.
- Access to the Claude model in the chosen AWS account and region. Claude Opus 5.6 requires 30-day data retention.
