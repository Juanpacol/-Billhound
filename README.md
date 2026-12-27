Billhound

Billhound helps a company check supplier invoices before paying them. It reads each invoice, warns about possible fraud and leaves the decision to a person.

It looks for three things: duplicate invoices, a change of bank account and unusual amounts. It is a demo in Spanish and English, and all its data is invented.

Status

The project is in progress. This section says what works today.

The API runs on a laptop with sample invoices. It can list invoices, show one, create an upload, correct a misread field and record the decision of an analyst. Every correction and decision keeps who made it and when.

The code that processes an uploaded invoice is written and tested. It checks the data, runs the three fraud rules and saves the result. The worker calls it when a file arrives, but the worker cannot run yet without the real services.

The first flags you see are part of the sample data. When you correct an invoice, the real rules run.

In AWS there is private storage for the PDFs, a queue, an empty database, a login with Cognito, the API and the web app on Amplify. They deploy on each merge to main that changes the app or the infrastructure.

The code that saves invoices in that database and PDFs in that storage is written and tested on real AWS services. So is the command that creates the tables. The API in AWS checks the login and uses both. Each deploy updates the tables.

The web app shows the list of sample invoices in Spanish or English, with their status and flags. It has a status filter and refreshes by itself while an invoice is being read.

Open an invoice to see its data, its PDF and the reason of each flag, correct a misread field, and approve or reject it. The sample invoices have no PDF yet.

You can also upload a PDF of your own and see it before you send it. With the sample data, nothing leaves the browser and the data it shows is invented.

The web app can also use the API in AWS, with the Cognito login. The full flow there is not tested with a real user yet.

Still missing: reading invoices with a model and the deploy of the worker.

Run the API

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

Run the web app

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

How it is built

The backend is written in Rust and the infrastructure in TypeScript with AWS CDK. The web app uses React.

The business rules do not know about AWS, the database or the model. That is why the API can run today with everything in memory.

Read more

CLAUDE.md has the architecture and the rules of the project. docs/decisions.md explains the main choices and what we gave up. docs/plan/README.md has the work plan. docs/aws-teardown.md explains how to delete everything from AWS. app/backend/contracts/openapi.json describes the API.
