Work plan

The work is split into seven blocks for a team of six. One person does block 1 first. After that, blocks 2 to 7 run in parallel, one person each, because every block works against fakes and owns its own folders.

Order

```
01-foundation
├── 02-fraud-and-worker
├── 03-api
├── 04-database
├── 05-reader-and-storage
├── 06-web
└── 07-infra-and-ci
        └── end-to-end check (all blocks)
```

Three tasks do not wait for block 1: the DSQL spike in block 4, and the synthetic invoices and Muse Spark spike in block 5. Start them on day one, because a bad spike result changes the plan.

Blocks 2 and 3 end with a small pull request that swaps fakes for real adapters. Only that last step waits for blocks 4 and 5.

The author of block 1 takes one of the parallel blocks afterwards. If someone is missing, take blocks 2, 4 and 5 first, because they carry the most risk.

How to start a block

Pick a block with no owner and tell the team. Read CLAUDE.md, then block 1, then your own block file. You do not need the others.

Each step in a block is one pull request with its own user story in Azure Boards. Create or pick the story first, then use its number in the branch, the commits and the pull request title. For story 12 the branch looks like this.

```
git config core.hooksPath .githooks
git switch main && git pull --rebase
git switch -c AB-12-add-invoice-upload
```

Merge small and often. Rebase on main every day.

Who owns what

```
app/backend/
  Cargo.toml, Cargo.lock       block 1
  domain/                      block 1
    src/fraud/                 block 2
    src/validation.rs          block 2
  application/                 block 1
    src/process_invoice.rs     block 2
    src/create_invoice.rs      block 3
    src/list_invoices.rs       block 3
    src/get_invoice.rs         block 3
    src/decide_invoice.rs      block 3
    src/correct_invoice.rs     block 3
  contracts/                   block 1
  infrastructure/fakes/        block 1
  infrastructure/dsql/         block 4
  infrastructure/s3/           block 5
  infrastructure/muse_spark/   block 5
  entrypoints/api/             block 3
  entrypoints/worker/          block 2
  migrations/                  block 4
app/web/                       block 6
fixtures/                      block 5
infra/                         block 7
.github/, scripts/             block 7
docs/spikes/dsql.md            block 4
docs/spikes/muse-spark.md      block 5
docs/aws-teardown.md           block 7
docs/plan/, docs/decisions.md  block 1
.gitignore                     block 1
```

The deepest path wins. Block 1 creates every backend crate as a stub and then hands each folder to its owner.

Edit only files you own. If you need a change elsewhere, ask the owner or send them a separate small pull request.

A new library goes in the Cargo.toml of your own crate, not the workspace one. Cargo.lock will still change in many branches. On a conflict, take the version from main and run cargo build again.

A change to a frozen contract goes in its own pull request, reviewed by every block that uses it. Do not mix it with other work.

Service goals

These numbers are starting values. Measure them in the end-to-end check and change them if they turn out to be wrong.

Speed: 95 of every 100 invoices are ready for review within two minutes of the upload, while Muse Spark is available.

Safety: sending the same message again never creates a second result. No invoice stays Pending for more than an hour without the analyst seeing a notice.

Accuracy: every total, tax ID, invoice number and bank account in the normal fixtures is read correctly, in Spanish and in English.

End-to-end check

The owner of block 7 leads this once everything is deployed. Upload and approve five normal invoices from one supplier, then upload one invoice for each fraud rule. The files are in fixtures.

It passes when each bad invoice shows its flag, the analyst can decide on it in Spanish and in English, and sending a queue message again changes nothing.

Also upload a file that is not an invoice, and correct one field before deciding. Write down the time each invoice took and compare it with the service goals.

Open decisions

CLAUDE.md does not settle these points. The plan uses the simplest option for each. Object before block 1 is merged, because changes get expensive later.

Queue message: S3 sends its own event to SQS when a file arrives. The API does not send messages, so there is no custom format.

Supplier identity: two invoices belong to the same supplier when the tax ID matches, ignoring case, spaces and punctuation. An invoice without a tax ID is marked as failed.

Amounts: whole numbers in hundredths, plus a three-letter currency code. Zero and negative totals are marked as failed, so credit notes are not supported.

Bank account rule: compare with the last approved invoice that has an account. If the new invoice has no account, there is no flag.

History for duplicates: every invoice read before counts, including rejected ones. Only the later invoice gets the flag.

Decisions: one final decision per invoice, with an optional note. There is no undo.

Corrections: an analyst can correct any field while the invoice is InReview. The fraud rules run again, and the values the model read are never lost. A failed invoice cannot be corrected.

Rules after a correction: compare with every other invoice of the supplier, even later ones. Flags already raised on other invoices do not change.

Failed files: the analyst sees the failure and uploads the file again as a new invoice. There is no retry button.

Users: an administrator creates them in Cognito with a readable username. There is no sign-up and there are no roles, so every user is an analyst.

Environments: one AWS environment in us-east-1, deployed on each merge to main that changes the app or the infrastructure. Tests against real DSQL use a separate throwaway cluster.

Database access: the Lambda functions use the DSQL admin role. This is acceptable for a demo with synthetic data, not for real use.

CDK language: TypeScript, because CDK has no official Rust support and the team already uses TypeScript.

CI checks: only backend-test and web-test block a merge, because the project still changes a lot. The infrastructure checks only warn.

The conventions workflow, which asks for a user story in each pull request, is turned off. When the team joins, turn it on with gh workflow enable conventions.yml, restore the commit-msg hook, make all the checks block again and ask for one approval.
