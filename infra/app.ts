import { App } from "aws-cdk-lib";
import { BillhoundStack } from "./billhound-stack.ts";

const app = new App();

new BillhoundStack(app, "Billhound", {
  env: { account: process.env.CDK_DEFAULT_ACCOUNT, region: "us-east-1" },
  description: "Billhound demo",
});
