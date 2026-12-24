import { CfnOutput, Duration, Stack, type StackProps } from "aws-cdk-lib";
import { CfnCluster } from "aws-cdk-lib/aws-dsql";
import { BlockPublicAccess, Bucket, EventType, HttpMethods } from "aws-cdk-lib/aws-s3";
import { SqsDestination } from "aws-cdk-lib/aws-s3-notifications";
import { Queue } from "aws-cdk-lib/aws-sqs";
import type { Construct } from "constructs";

// The web app on a developer's computer. AB#261 adds the Amplify address.
const WEB_ORIGINS = ["http://localhost:5173"];

export class BillhoundStack extends Stack {
  constructor(scope: Construct, id: string, props: StackProps) {
    super(scope, id, props);

    // CDK keeps the bucket and its files if the stack is deleted.
    const invoices = new Bucket(this, "Invoices", {
      blockPublicAccess: BlockPublicAccess.BLOCK_ALL,
      enforceSSL: true,
      cors: [{ allowedMethods: [HttpMethods.PUT], allowedOrigins: WEB_ORIGINS, allowedHeaders: ["content-type"] }],
    });

    const failed = new Queue(this, "FailedInvoices", { retentionPeriod: Duration.days(14) });
    const pending = new Queue(this, "PendingInvoices", {
      // Six times the three-minute worker timeout, as AWS recommends.
      visibilityTimeout: Duration.minutes(18),
      deadLetterQueue: { queue: failed, maxReceiveCount: 3 },
    });

    invoices.addEventNotification(EventType.OBJECT_CREATED, new SqsDestination(pending), { prefix: "invoices/" });

    const database = new CfnCluster(this, "Database", {
      deletionProtectionEnabled: true,
      tags: [{ key: "Name", value: "billhound" }],
    });
    new CfnOutput(this, "DatabaseEndpoint", { value: database.attrEndpoint });
  }
}
