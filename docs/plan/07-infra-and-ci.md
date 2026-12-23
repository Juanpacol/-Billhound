# Block 7: Infrastructure and CI

## Delivers

Everything that runs in AWS, the CI checks and the automatic deploy.

## Owns

The folders infra/, .github/ and scripts/, and amplify.yml in the root. The existing conventions check and its scripts now belong here too. Do not loosen them.

## Depends on

The crate names, settings and queue message from block 1. The stub binaries from block 1 are enough to build and deploy the stack, so this block does not wait for the others.

Someone with admin access to AWS must run the CDK bootstrap, create the role that GitHub Actions uses, and connect the repository to Amplify. Ask for this on day one.

## Gives others

The backend settings on each Lambda function, as named in block 1. The four `VITE_` settings for block 6. A deployed environment for the end-to-end check.

## Steps

### `AB#<number>: Check that the domain has no outside dependencies`

Add a script that lists the dependencies of billhound-domain with cargo tree. It fails if it finds anything outside a short allowed list: chrono, uuid, thiserror and what they need.

Run it in CI on every pull request. An allowed list is safer than a blocked list, because a new AWS, SQL or HTTP library fails without anyone having to name it.

### `AB#<number>: Run backend and web checks in CI`

Run formatting, clippy and tests for the backend, and the tests and build for the web app. Skip the web job until app/web exists. Tests that need AWS stay out of CI.

The team has not agreed on these checks yet. Confirm them before merging this step.

### `AB#<number>: Add storage, queue and database stack`

Create a CDK app in TypeScript with one stack. Add a private S3 bucket, an SQS queue, a dead-letter queue and a DSQL cluster. S3 tells the queue when a file arrives under invoices/.

Allow browser uploads with PUT from the web app address only. Move a message to the dead-letter queue after three failed attempts. Turn on deletion protection for the cluster.

### `AB#<number>: Add worker and API functions`

Build both binaries with cargo-lambda. Connect the worker to the queue, one message at a time. Give it a timeout of three minutes and give the queue a visibility timeout of 18 minutes.

Give each function only what it needs. The worker reads the bucket and the Muse Spark key. The API signs uploads and downloads, and cannot read the key. Both connect to DSQL.

CDK holds only the name of the SSM parameter. A person saves the real key by hand as a SecureString, so it never appears in the code or in the build logs.

### `AB#<number>: Add login and API Gateway`

Create the Cognito user pool, with sign-up turned off and usernames that people can read. Add a web client with no secret that uses the code flow with PKCE.

Create an HTTP API with a JWT authorizer on every route. Allow calls from the web app address and from localhost for development.

### `AB#<number>: Deploy on merge to main`

GitHub Actions gets short-lived AWS access through OIDC, with no stored keys. The role accepts only this repository and the main branch. Deploy the stack first, then run the migrate binary from block 4.

Run one deploy at a time. If the migration fails, the workflow fails. New migrations must work with the old code too, because both run together for a moment.

### `AB#<number>: Publish the web app and add alarms`

Add amplify.yml to build app/web, and fill in the four `VITE_` settings. Add a CloudWatch alarm for messages in the dead-letter queue and for API errors. Keep logs for 30 days.

The invoices in the dead-letter queue stay `Pending`. Fix the cause and send the messages back to the main queue. The worker handles repeated messages safely.

## Done when

A test branch that adds sqlx to the domain fails in CI. A merge to main deploys without manual steps. A call to the API without a token returns 401.

A PDF uploaded through the web app reaches the worker. The end-to-end check in the README passes.

```
cd infra
npm ci
npm test
npx cdk synth
npx cdk diff
```
