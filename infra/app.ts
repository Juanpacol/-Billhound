import { App } from "aws-cdk-lib";
import { Code } from "aws-cdk-lib/aws-lambda";
import { BillhoundStack } from "./billhound-stack.ts";
import { GithubStack } from "./github-stack.ts";

const app = new App();
const env = { account: process.env.CDK_DEFAULT_ACCOUNT, region: "us-east-1" };

// npm run build creates this file.
const apiCode = Code.fromAsset("../app/backend/target/lambda/billhound-api/bootstrap.zip");

new BillhoundStack(app, "Billhound", { env, description: "Billhound demo", apiCode });
new GithubStack(app, "BillhoundGithub", { env, description: "GitHub Actions access for Billhound" });
