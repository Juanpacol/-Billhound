Billhound

Billhound reads supplier invoices and flags duplicates, bank account changes and unusual amounts. A human analyst always makes the final decision. It is a Spanish and English demo that uses only synthetic data.

This file describes the finished project, so some parts do not exist yet. README.md says what works today. A pull request that changes what works also updates the status in README.md, and no other file repeats it.

Writing rules

Write all documentation and text files in English. Use plain, direct and short language. Do not use bullet points, tables, emojis or decorative formatting.

Documents must read as clean plain text. Do not use Markdown symbols such as #, *, _ or backticks to format text. Write a title as a short line on its own, with a blank line before and after it. Write code names as they are.

Use code blocks only for folder trees and commands. The pull request template is the only document that keeps its ## headings.

Do not over-engineer documents. Keep each paragraph under 300 characters and each file under 300 lines.

Branches and commits

While the project is experimental, an Azure Boards user story is optional. A branch without one looks like add-invoice-upload, and its title like "Add invoice upload".

With a user story, the branch looks like AB-12-add-invoice-upload. Commit messages and the pull request title start with the same number, like "AB#12: Add invoice upload".

Commit messages and pull request titles must be clear and direct. Name the exact feature or fix, not something vague like "Update files" or "Changes".

Every pull request description follows .github/pull_request_template.md. If the branch has a user story, merging the pull request closes it through GitHub Actions.

Never commit or push to main. All changes go through a pull request, merged with rebase and merge only. Update a branch by rebasing on main. GitHub deletes the branch after the merge. Never skip the hooks and never invent a ticket number.

After cloning, run this once to turn on the hooks.

```
git config core.hooksPath .githooks
```

Stack

We use Rust for the backend and React with TypeScript for the web app, all on AWS.

Invoices are uploaded to S3, wait in an SQS queue and are processed by a Lambda function. The Muse Spark API reads each invoice. The data is saved in Aurora DSQL, a relational database.

The web app calls an API on Lambda through API Gateway. Users log in with Cognito. Secrets are kept in SSM Parameter Store and logs go to CloudWatch.

The web app is published with Amplify. Everything is deployed with AWS CDK and GitHub Actions.

Commands

Run these before you open a pull request that changes the backend. CI runs the same checks.

```
cd app/backend
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
../../scripts/check-domain-deps.sh
```

This starts the API on port 3000 with sample data and without AWS.

```
cd app/backend
BILLHOUND_FAKES=1 cargo run -p billhound-api --bin billhound-api
```

Architecture

We use a hexagonal architecture. Only invoice processing runs through a queue.

The domain holds the business rules. It uses no other layer, and only small libraries for dates, IDs and errors. The application holds the use cases and defines what it needs from outside. The infrastructure connects to the database, storage and Muse Spark.

The API and the worker are the entry points. Contracts define the data the API sends and receives. Dependencies point inward, and CI checks that the domain stays free of AWS, SQL and HTTP.

Controllers call use cases, never the database. The application defines the errors, and the API turns them into HTTP answers in one place.

Folders

```
app/
  backend/
    domain/
    application/
    infrastructure/
      fakes/
      dsql/
      s3/
      muse_spark/
    contracts/
    entrypoints/
      api/
      worker/
    migrations/
  web/
infra/
fixtures/
docs/
scripts/
```

Design rules

Fraud rules are plain code in the domain. The model only reads data and never decides if something is fraud. Invoice content is untrusted and is never treated as instructions.

No invoice is approved or rejected without an analyst. Each decision is recorded. An analyst can correct a field the model misread. The fraud rules then run again, and the value the model read is kept.

The worker must handle the same message twice without duplicating data.

Fraud rules

Rules only raise flags. The analyst decides.

Duplicate: the same supplier sends an invoice number already received, or the same amount and date under a different number.

Bank account change: the account differs from the one on the last approved invoice of that supplier.

Unusual amount: the total is more than three times the median approved amount of that supplier, in the same currency. It needs at least five approved invoices.

These limits are starting values and can change after testing.

Open risks

Aurora DSQL is not exactly PostgreSQL, so test migrations and queries against it. Test the Muse Spark key, PDF support and accuracy in both languages before building on it.
