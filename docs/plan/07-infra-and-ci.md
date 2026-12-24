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

The AWS steps have their own user stories, AB#252 to AB#262, and follow this order. AB#252, the secure AWS account, is done and has no pull request.

### `AB#253: Create CDK app and deploy empty stack`

Create a CDK app in TypeScript with one empty stack. Run the CDK bootstrap once in us-east-1, then deploy from your computer. This proves that the account, the credentials and CDK work together.

### `AB#254: Deploy the stack on merge to main`

GitHub Actions gets short-lived AWS access through OIDC, with no stored keys. The role accepts only this repository and the main branch. Run one deploy at a time.

Every pull request runs the infra tests and shows the CDK diff in the run summary. It uses a second role that can only read our stack templates. Read the diff before merging.

Both roles live in their own stack, BillhoundGithub. GitHub never deploys that stack. A person with admin access runs `npx cdk deploy BillhoundGithub` when it changes.

### `AB#255: Add invoice storage and queue`

Add a private S3 bucket, an SQS queue and a dead-letter queue. S3 tells the queue when a file arrives under invoices/. Allow browser uploads with PUT from the web app address only.

Move a message to the dead-letter queue after three failed attempts. Give the queue a visibility timeout of 18 minutes.

The allowed address is http://localhost:5173 until AB#261 adds the Amplify one. CDK also creates a small Lambda function that connects the bucket to the queue during a deploy.

### `AB#256: Add the Aurora DSQL cluster`

Add one DSQL cluster with deletion protection. Create no tables here, because block 4 owns the migrations.

The stack output DatabaseEndpoint holds the address. There is no password. Connect with psql and an IAM token that expires in 15 minutes.

```
export PGSSLMODE=require
export PGPASSWORD=$(aws dsql generate-db-connect-admin-auth-token --hostname <address>)
psql -h <address> -U admin -d postgres -c "SELECT 1"
```

### `AB#257: Add the worker function`

Build the worker with cargo-lambda. Connect it to the queue, one message at a time, with a timeout of three minutes. It reads the bucket and the Muse Spark key and connects to DSQL, nothing else.

CDK holds only the name of the SSM parameter. A person saves the real key by hand as a SecureString, so it never appears in the code or in the build logs.

### `AB#258: Add login with Cognito`

Create the Cognito user pool, with sign-up turned off and usernames that people can read. Add a web client with no secret that uses the code flow with PKCE.

### `AB#259: Add the API function and API Gateway`

Build the API with cargo-lambda. Put it behind an HTTP API with a JWT authorizer on every route. Allow calls from the web app address and from localhost for development.

The API signs uploads and downloads and connects to DSQL. It cannot read the Muse Spark key.

### `AB#260: Run database migrations on deploy`

Deploy the stack first, then run the migrate binary from block 4. If the migration fails, the workflow fails. New migrations must work with the old code too, because both run together for a moment.

### `AB#261: Publish the web app with Amplify`

Add amplify.yml to build app/web, and fill in the four `VITE_` settings. Update the allowed web address in S3, the API and Cognito.

### `AB#262: Add logs and alarms`

Add a CloudWatch alarm for messages in the dead-letter queue and for API errors, with an email notice. Keep logs for 30 days.

The invoices in the dead-letter queue stay `Pending`. Fix the cause and send the messages back to the main queue. The worker handles repeated messages safely.

The two CI checks below do not use AWS and can be done at any time after block 1. They have no user stories yet.

### `AB#<number>: Check that the domain has no outside dependencies`

Add a script that lists the dependencies of billhound-domain with cargo tree. It fails if it finds anything outside a short allowed list: chrono, uuid, thiserror and what they need.

Run it in CI on every pull request. An allowed list is safer than a blocked list, because a new AWS, SQL or HTTP library fails without anyone having to name it.

### `AB#<number>: Run backend and web checks in CI`

Run formatting, clippy and tests for the backend, and the tests and build for the web app. Skip the web job until app/web exists. Tests that need AWS stay out of CI.

The team has not agreed on these checks yet. Confirm them before merging this step.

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
