import { App } from "aws-cdk-lib";
import { BillhoundStack } from "./billhound-stack.ts";
import { GithubStack } from "./github-stack.ts";

const app = new App();
const env = { account: process.env.CDK_DEFAULT_ACCOUNT, region: "us-east-1" };

new BillhoundStack(app, "Billhound", { env, description: "Billhound demo" });
new GithubStack(app, "BillhoundGithub", { env, description: "GitHub Actions access for Billhound" });
