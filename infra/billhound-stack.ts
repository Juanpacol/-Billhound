import { CfnOutput, Duration, Stack, type StackProps } from "aws-cdk-lib";
import {
  AccountRecovery,
  CfnManagedLoginBranding,
  FeaturePlan,
  ManagedLoginVersion,
  OAuthScope,
  UserPool,
} from "aws-cdk-lib/aws-cognito";
import { CfnCluster } from "aws-cdk-lib/aws-dsql";
import { BlockPublicAccess, Bucket, EventType, HttpMethods } from "aws-cdk-lib/aws-s3";
import { SqsDestination } from "aws-cdk-lib/aws-s3-notifications";
import { Queue } from "aws-cdk-lib/aws-sqs";
import type { Construct } from "constructs";

// The web app on a developer's computer. AB#261 adds the Amplify address.
const WEB_ORIGINS = ["http://localhost:5173"];

// Every login address in the region must be different, so it ends in random
// characters. Changing it changes the address of the login page.
const LOGIN_PREFIX = "billhound-7c41e9";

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

    // Only an administrator creates users and resets their passwords.
    const users = new UserPool(this, "Users", {
      // The new login page and its Spanish version need this plan.
      featurePlan: FeaturePlan.ESSENTIALS,
      selfSignUpEnabled: false,
      signInAliases: { username: true },
      signInCaseSensitive: false,
      accountRecovery: AccountRecovery.NONE,
      passwordPolicy: { minLength: 12 },
    });
    const loginPage = users.addDomain("LoginPage", {
      cognitoDomain: { domainPrefix: LOGIN_PREFIX },
      managedLoginVersion: ManagedLoginVersion.NEWER_MANAGED_LOGIN,
    });

    // Anyone can read the code of a web app, so this client has no secret.
    const webUrls = WEB_ORIGINS.map((origin) => `${origin}/`);
    const webClient = users.addClient("WebClient", {
      generateSecret: false,
      oAuth: {
        flows: { authorizationCodeGrant: true, implicitCodeGrant: false },
        scopes: [OAuthScope.OPENID],
        callbackUrls: webUrls,
        logoutUrls: webUrls,
      },
      preventUserExistenceErrors: true,
      refreshTokenValidity: Duration.days(1),
    });
    // The login page does not work without a style, so use the default one.
    new CfnManagedLoginBranding(this, "LoginStyle", {
      userPoolId: users.userPoolId,
      clientId: webClient.userPoolClientId,
      useCognitoProvidedValues: true,
    });
    new CfnOutput(this, "LoginAuthority", { value: users.userPoolProviderUrl });
    new CfnOutput(this, "LoginDomain", { value: loginPage.baseUrl() });
    new CfnOutput(this, "WebClientId", { value: webClient.userPoolClientId });
  }
}
