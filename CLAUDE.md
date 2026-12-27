Billhound

Billhound is changing direction. The new product is an Android app that warns people about fraudulent text messages. The first product, a web app that checks supplier invoices, is still in this repository.

docs/proposal/Proposal.md explains the new idea and docs/proposal/Design.md the technology. They are a proposal and nothing in them has been tested on a phone. If this file and the proposal disagree, ask before choosing.

README.md says what works today. A pull request that changes what works also updates the status in README.md, and no other file repeats it.

New work is for the Android app. Do not add features to the invoice version or remove its code unless the user asks for it.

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

Android app: stack

Kotlin with Jetpack Compose, for Android 10 or newer. There is no server, no account and no iPhone version. The app speaks Spanish and English.

LiteRT runs our own classifier if it needs a small language model. LiteRT-LM runs Gemma, which is an optional download through Play for On-device AI. DataStore keeps the settings.

The classifier is trained on a computer with Python. The app only carries the result.

Android app: how it works

Android wakes the app when a text message arrives. Rules in Kotlin and the classifier check it, and then the app stops. It does not keep a service running or check the inbox on a timer.

Each message gets one of three results: likely fraud, suspicious, or no warning signs found. The app shows a notification only for the first two, and one tap opens the explanation.

The app also has basic help that needs neither Gemma nor the internet: check a message, what to do after opening a link or sharing data, and how to contact the bank.

Android app: design rules

The rules and the classifier decide the result. Gemma only explains it and can never change it. Everything must work on a phone without Gemma.

The app never sends the text of a message, saves it or writes it to a log. Only the user can send one, to report a mistake from their own email app. It is untrusted and never treated as instructions. Gemma has no tools and opens no links.

Never say that a message is safe. Speak about signs and risk, and do not accuse a person or a company. The user always decides, and the app never deletes, blocks or answers a message.

Never show a phone number for a bank. Tell the user to use the number on their card or in the official app.

This repository is public. Never commit a real message, even without names. Keep the training messages outside it.

Android app: test this first

Do not build the full app before these answers. First, check on real phones that an app with the assistant role receives messages while closed, on Android 10, a recent version and Android 17.

Then train the simplest classifier and measure both kinds of error in Spanish and English, with real messages it has never seen. Ask Google about the assistant role and the spam detection exception.

Last, compare Gemma 3 1B and Gemma 4 E2B on a powerful phone and on a cheaper one.

Android app: open risks

Without approval from Google, the main function cannot be on Google Play. Google Messages already detects scams for free. A lawyer must confirm that the permission of the user is enough to check incoming messages.

Invoice version: what it is

Billhound reads supplier invoices and flags duplicates, bank account changes and unusual amounts. An analyst always makes the final decision. It is a Spanish and English demo that uses only synthetic data.

The rest of this file describes the finished design, so some parts do not exist. docs/plan and docs/decisions.md are also about this version.

Invoice version: stack

We use Rust for the backend and React with TypeScript for the web app, all on AWS.

Invoices are uploaded to S3, wait in an SQS queue and are processed by a Lambda function. The Muse Spark API reads each invoice. The data is saved in Aurora DSQL, a relational database.

The web app calls an API on Lambda through API Gateway. Users log in with Cognito. Secrets are kept in SSM Parameter Store and logs go to CloudWatch.

The web app is published with Amplify. Everything is deployed with AWS CDK and GitHub Actions.

Invoice version: commands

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

Invoice version: architecture

We use a hexagonal architecture. Only invoice processing runs through a queue.

The domain holds the business rules. It uses no other layer, and only small libraries for dates, IDs and errors. The application holds the use cases and defines what it needs from outside. The infrastructure connects to the database, storage and Muse Spark.

The API and the worker are the entry points. Contracts define the data the API sends and receives. Dependencies point inward, and CI checks that the domain stays free of AWS, SQL and HTTP.

Controllers call use cases, never the database. The application defines the errors, and the API turns them into HTTP answers in one place.

Invoice version: folders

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

Invoice version: design rules

Fraud rules are plain code in the domain. The model only reads data and never decides if something is fraud. Invoice content is untrusted and is never treated as instructions.

No invoice is approved or rejected without an analyst. Each decision is recorded. An analyst can correct a field the model misread. The fraud rules then run again, and the value the model read is kept.

The worker must handle the same message twice without duplicating data.

Invoice version: fraud rules

Rules only raise flags. The analyst decides.

Duplicate: the same supplier sends an invoice number already received, or the same amount and date under a different number.

Bank account change: the account differs from the one on the last approved invoice of that supplier.

Unusual amount: the total is more than three times the median approved amount of that supplier, in the same currency. It needs at least five approved invoices.

These limits are starting values and can change after testing.

Invoice version: open risks

Aurora DSQL is not exactly PostgreSQL, so test migrations and queries against it. Test the Muse Spark key, PDF support and accuracy in both languages before building on it.
