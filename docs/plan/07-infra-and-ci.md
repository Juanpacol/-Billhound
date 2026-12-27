Block 7: Infrastructure and CI

Delivers

Everything that runs in AWS, the CI checks and the automatic deploy.

Owns

The folders infra/, .github/ and scripts/, and docs/aws-teardown.md. The existing conventions check and its scripts now belong here too. Do not loosen them.

Depends on

The crate names, settings and queue message from block 1. The stub binaries from block 1 are enough to build and deploy the stack, so this block does not wait for the others.

Someone with admin access to AWS must run the CDK bootstrap and create the role that GitHub Actions uses. Ask for this on day one.

Gives others

The backend settings on each Lambda function, as named in block 1. The four VITE_ settings for block 6. A deployed environment for the end-to-end check.

Steps

The AWS steps have their own user stories, AB#252 to AB#262, and follow this order. AB#252, the secure AWS account, is done and has no pull request.

AB#253: Create CDK app and deploy empty stack

Create a CDK app in TypeScript with one empty stack. Run the CDK bootstrap once in us-east-1, then deploy from your computer. This proves that the account, the credentials and CDK work together.

AB#254: Deploy the stack on merge to main

GitHub Actions gets short-lived AWS access through OIDC, with no stored keys. The role accepts only this repository and the main branch. Run one deploy at a time.

Every pull request runs the infra tests and shows the CDK diff in the run summary. It uses a second role that can only read our stack templates. Read the diff before merging.

Both roles live in their own stack, BillhoundGithub. GitHub never deploys that stack. A person with admin access runs npx cdk deploy BillhoundGithub when it changes.

AB#255: Add invoice storage and queue

Add a private S3 bucket, an SQS queue and a dead-letter queue. S3 tells the queue when a file arrives under invoices/. Allow browser uploads with PUT from the web app address only.

Move a message to the dead-letter queue after three failed attempts. Give the queue a visibility timeout of 18 minutes.

The allowed addresses are http://localhost:5173 and the one on Amplify. CDK also creates a small Lambda function that connects the bucket to the queue during a deploy.

AB#256: Add the Aurora DSQL cluster

Add one DSQL cluster with deletion protection. Create no tables here, because block 4 owns the migrations.

The stack output DatabaseEndpoint holds the address. There is no password. Connect with psql and an IAM token that expires in 15 minutes.

```
export PGSSLMODE=require
export PGPASSWORD=$(aws dsql generate-db-connect-admin-auth-token --hostname <address>)
psql -h <address> -U admin -d postgres -c "SELECT 1"
```

AB#257: Add the worker function

Build the worker with cargo-lambda. Connect it to the queue, one message at a time, with a timeout of three minutes. It reads the bucket and the Muse Spark key and connects to DSQL, nothing else.

CDK holds only the name of the SSM parameter. A person saves the real key by hand as a SecureString, so it never appears in the code or in the build logs.

The worker needs permission to list the bucket and not only to read it. Without it, S3 answers that access is denied when a file is missing, and the worker would try again for nothing.

Process at most two invoices at a time, with the maximum concurrency setting of the queue connection. The rest wait in the queue, so a large batch cannot overload Muse Spark or raise the cost quickly.

AB#258: Add login with Cognito

Create the Cognito user pool, with sign-up turned off and usernames that people can read. Add a web client with no secret that uses the code flow with PKCE.

The stack outputs LoginAuthority, WebClientId and LoginDomain are the three Cognito settings of the web app.

An administrator creates each user in the Cognito console, with a username, no email and a temporary password. The person chooses a new password at the first login. An administrator also resets forgotten passwords.

AB#259: Add the API function and API Gateway

Build the API with cargo-lambda. Put it behind an HTTP API with a JWT authorizer on every route. Allow calls from the web app address and from localhost for development.

The API signs uploads and downloads and connects to DSQL. It cannot read the Muse Spark key.

Only GET and POST go to the function. API Gateway answers the browser checks before a call by itself, because those checks carry no token.

The stack output ApiUrl is the address of the API. CI builds the function once, and the diff and the deploy use that same file.

Limit API Gateway to 10 requests per second, with short bursts of 20. These are starting values for a small demo.

AB#260: Run database migrations on deploy

Deploy the stack first, then run the migrate binary from block 4. If the migration fails, the workflow fails. Running it again changes nothing.

The new code runs for a moment before its migration, and longer if the migration fails. So merge a migration first, and the code that needs it in a later pull request. The code already running must also work after the migration.

The deploy role needs permission to connect to the database. That role is in BillhoundGithub, so an administrator deploys that stack before this change is merged.

AB#261: Publish the web app with Amplify

Create the Amplify app in the stack, without a connection to GitHub. After each deploy, GitHub Actions builds app/web with the four VITE_ settings and uploads it. So Amplify needs no access to the repository.

Allow the web address in S3, the API and Cognito. Send security headers, so the browser runs only the code of the app.

The deploy role needs permission to upload to Amplify. That role is in BillhoundGithub, so an administrator deploys that stack before this change is merged.

Then test the published app by hand. Log in, upload a normal invoice, one with a flag and a file that is not an invoice, and record a decision.

AB#262: Add logs and alarms

Add a CloudWatch alarm for messages in the dead-letter queue and for API errors, with an email notice. Keep logs for 30 days.

The invoices in the dead-letter queue stay Pending. Fix the cause and send the messages back to the main queue. The worker handles repeated messages safely.

The step below without a number has no user story yet.

AB#302: Write the AWS teardown guide

Write docs/aws-teardown.md, with the steps to delete everything and stop all charges. Include turning off DSQL deletion protection and emptying the bucket, because both block a normal delete. End with how to check that nothing is left.

Step 13: Start the API and web app with one command

Add scripts/dev.sh, which starts the API with fakes on port 3000 and the web app on port 5173, and stops both together. Vite forwards API calls to port 3000, so the browser sees one address and does not block them.

The Vite change is in app/web, so the owner of block 6 reviews it. This command never uses AWS, and uploads do not reach real storage. Without the Cognito settings the web app skips the login, and the local API uses the name local-analyst.

AB#269: Test the backend and check the domain dependencies in CI

Run formatting, clippy and tests for the backend on every pull request. Tests that need AWS stay out of CI.

A script lists the libraries that billhound-domain uses, with cargo tree. It fails if it finds anything outside a short allowed list: chrono, uuid and thiserror.

An allowed list is safer than a blocked list, because a new AWS, SQL or HTTP library fails without anyone having to name it.

AB#301: Test the web app in CI

Run the tests and the build of app/web on every pull request.

AB#303: Keep only the basic checks

Only backend-test and web-test block a merge. The infrastructure checks run when the backend or infra/ changes. A deploy still needs infra-test to pass.

Done when

A test branch that adds sqlx to the domain fails in CI. A merge to main deploys without manual steps. A call to the API without a token returns 401.

A PDF uploaded through the web app reaches the worker. The end-to-end check in the README passes.

```
cd infra
npm ci
npm test
npm run build
npx cdk synth
npx cdk diff
```
