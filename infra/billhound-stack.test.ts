import { test } from "node:test";
import { App } from "aws-cdk-lib";
import { Match, Template } from "aws-cdk-lib/assertions";
import { BillhoundStack } from "./billhound-stack.ts";

const template = Template.fromStack(new BillhoundStack(new App(), "Billhound", {}));

test("the invoice bucket is private", () => {
  template.hasResourceProperties("AWS::S3::Bucket", {
    PublicAccessBlockConfiguration: {
      BlockPublicAcls: true,
      BlockPublicPolicy: true,
      IgnorePublicAcls: true,
      RestrictPublicBuckets: true,
    },
  });
});

test("browsers can only upload with PUT from the web app", () => {
  template.hasResourceProperties("AWS::S3::Bucket", {
    CorsConfiguration: {
      CorsRules: [{ AllowedMethods: ["PUT"], AllowedOrigins: ["http://localhost:5173"] }],
    },
  });
});

test("only files under invoices/ reach the queue", () => {
  template.hasResourceProperties("Custom::S3BucketNotifications", {
    NotificationConfiguration: {
      QueueConfigurations: [
        {
          Events: ["s3:ObjectCreated:*"],
          Filter: { Key: { FilterRules: [{ Name: "prefix", Value: "invoices/" }] } },
        },
      ],
    },
  });
});

test("a message moves to the failed queue after three attempts", () => {
  template.hasResourceProperties("AWS::SQS::Queue", {
    VisibilityTimeout: 18 * 60,
    RedrivePolicy: {
      deadLetterTargetArn: { "Fn::GetAtt": [Match.stringLikeRegexp("^FailedInvoices"), "Arn"] },
      maxReceiveCount: 3,
    },
  });
});

test("the database cannot be deleted by mistake", () => {
  template.hasResourceProperties("AWS::DSQL::Cluster", { DeletionProtectionEnabled: true });
});

test("the database address is a stack output", () => {
  template.hasOutput("DatabaseEndpoint", {
    Value: { "Fn::GetAtt": [Match.stringLikeRegexp("^Database"), "Endpoint"] },
  });
});

test("only an administrator creates users", () => {
  template.hasResourceProperties("AWS::Cognito::UserPool", {
    AdminCreateUserConfig: { AllowAdminCreateUserOnly: true },
    AccountRecoverySetting: { RecoveryMechanisms: [{ Name: "admin_only", Priority: 1 }] },
  });
});

test("the login keeps the users if the stack is deleted", () => {
  template.hasResource("AWS::Cognito::UserPool", { DeletionPolicy: "Retain" });
});

test("the web client has no secret and uses only the code flow", () => {
  template.hasResourceProperties("AWS::Cognito::UserPoolClient", {
    GenerateSecret: false,
    AllowedOAuthFlows: ["code"],
    AllowedOAuthScopes: ["openid"],
    CallbackURLs: ["http://localhost:5173/"],
    LogoutURLs: ["http://localhost:5173/"],
  });
});

test("the login page has a style", () => {
  template.hasResourceProperties("AWS::Cognito::UserPoolDomain", { ManagedLoginVersion: 2 });
  template.hasResourceProperties("AWS::Cognito::ManagedLoginBranding", { UseCognitoProvidedValues: true });
});
