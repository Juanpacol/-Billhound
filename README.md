Billhound

Billhound helps people notice fraud before they lose money. It shows the warning signs in simple words, and a person always decides.

The project is changing direction. It began as a web app that checks supplier invoices. The new idea is an Android app that warns people about fraudulent text messages, in Spanish and English.

Status of the Android app

There is no code yet. The idea is in docs/proposal/Proposal.md and the technology in docs/proposal/Design.md. Nothing has been tested on a phone.

The first step is a small test app. It must show that Android lets Billhound receive text messages while it is closed. Google must also accept this use, because the main function depends on it.

Status of the invoice version

It works as a demo with invented data. Its code stays here until the team decides what to keep. The Android design does not use it.

An analyst can see the list of invoices, upload a PDF, read the reason of each flag, correct a misread field, and approve or reject. It looks for duplicate invoices, a change of bank account and unusual amounts.

On a laptop, the web app and the API run with sample invoices and without AWS. The web app has its own copy of the data, so nothing leaves the browser.

In AWS there is a login with Cognito, the API, a database, private storage for the PDFs and a queue. The web app is at https://main.d2yvqxs1ntvagj.amplifyapp.com and needs a user. The full flow there is not tested with a real user yet.

A merge to main that changes the app or the infrastructure deploys to AWS. This can cost a little money. docs/aws-teardown.md explains how to delete everything.

Two parts are missing: reading invoices with a model, and the worker in AWS. So an uploaded invoice stays as Reading there.

Run the invoice API

Install Rust with rustup. The right version downloads by itself. You do not need an AWS account.

```
cd app/backend
BILLHOUND_FAKES=1 cargo run -p billhound-api --bin billhound-api
```

In another terminal, list the invoices, then approve one that has a flag. The second command needs jq, and sends the data you saw along with the decision. The data goes back to the start when you stop the API.

```
curl http://localhost:3000/invoices
INVOICE=http://localhost:3000/invoices/00000000-0000-0000-0000-000000000002
curl -s $INVOICE | jq '{outcome: "approved", seen: .data}' | curl $INVOICE/decision -H "content-type: application/json" -d @-
```

Run the invoice web app

Install Node 24 or newer. The app uses its own sample invoices, so it needs neither the API nor AWS. Open http://localhost:5173 in the browser.

```
cd app/web
npm ci
npm run dev
```

To use the API in AWS, log in with the AWS CLI and write its addresses to a file that git ignores. You need jq and a Cognito user. Without the worker, an uploaded invoice stays as Reading.

```
cd app/web
aws cloudformation describe-stacks --region us-east-1 --stack-name Billhound | jq -r '
  .Stacks[0].Outputs | map({(.OutputKey): .OutputValue}) | add |
  "VITE_API_URL=\(.ApiUrl)",
  "VITE_COGNITO_AUTHORITY=\(.LoginAuthority)",
  "VITE_COGNITO_CLIENT_ID=\(.WebClientId)",
  "VITE_COGNITO_DOMAIN=\(.LoginDomain)"' > .env.aws
npm run dev -- --mode aws
```

Run the tests

The web and infrastructure tests need Node 24 or newer. None of these commands touch AWS.

```
cd app/backend
cargo test --workspace
cd ../web
npm ci
npm test
cd ../../infra
npm ci
npm test
```

How the invoice version is built

The backend is written in Rust and the infrastructure in TypeScript with AWS CDK. The web app uses React.

The business rules do not know about AWS, the database or the model. That is why the API can run with everything in memory.

Read more

CLAUDE.md has the rules of the project for both versions. docs/proposal has the idea and the design of the Android app.

For the invoice version, docs/decisions.md explains the main choices, docs/plan/README.md has the work plan and app/backend/contracts/openapi.json describes the API.
