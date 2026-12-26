import { CfnOutput, Duration, RemovalPolicy, Stack, type StackProps } from "aws-cdk-lib";
import { CorsHttpMethod, HttpApi, HttpMethod } from "aws-cdk-lib/aws-apigatewayv2";
import { HttpUserPoolAuthorizer } from "aws-cdk-lib/aws-apigatewayv2-authorizers";
import { HttpLambdaIntegration } from "aws-cdk-lib/aws-apigatewayv2-integrations";
import {
  AccountRecovery,
  CfnManagedLoginBranding,
  FeaturePlan,
  ManagedLoginVersion,
  OAuthScope,
  UserPool,
} from "aws-cdk-lib/aws-cognito";
import { CfnCluster } from "aws-cdk-lib/aws-dsql";
import { PolicyStatement } from "aws-cdk-lib/aws-iam";
import { Architecture, type Code, Function, Runtime } from "aws-cdk-lib/aws-lambda";
import { LogGroup, RetentionDays } from "aws-cdk-lib/aws-logs";
import { BlockPublicAccess, Bucket, EventType, HttpMethods } from "aws-cdk-lib/aws-s3";
import { SqsDestination } from "aws-cdk-lib/aws-s3-notifications";
import { Queue } from "aws-cdk-lib/aws-sqs";
import type { Construct } from "constructs";

// The web app on a developer's computer. AB#261 adds the Amplify address.
const WEB_ORIGINS = ["http://localhost:5173"];

// Every login address in the region must be different, so it ends in random
// characters. Changing it changes the address of the login page.
const LOGIN_PREFIX = "billhound-7c41e9";

interface BillhoundProps extends StackProps {
  apiCode: Code;
}

export class BillhoundStack extends Stack {
  constructor(scope: Construct, id: string, props: BillhoundProps) {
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

    const api = new Function(this, "Api", {
      code: props.apiCode,
      handler: "bootstrap",
      runtime: Runtime.PROVIDED_AL2023,
      architecture: Architecture.ARM_64,
      memorySize: 256,
      timeout: Duration.seconds(15),
      environment: { DSQL_ENDPOINT: database.attrEndpoint, INVOICE_BUCKET: invoices.bucketName },
      logGroup: new LogGroup(this, "ApiLogs", {
        retention: RetentionDays.ONE_MONTH,
        removalPolicy: RemovalPolicy.DESTROY,
      }),
    });
    // The links that the API signs can do only what the API itself can do.
    api.addToRolePolicy(
      new PolicyStatement({
        actions: ["s3:GetObject", "s3:PutObject"],
        resources: [invoices.arnForObjects("invoices/*")],
      }),
    );
    api.addToRolePolicy(
      new PolicyStatement({ actions: ["dsql:DbConnectAdmin"], resources: [database.attrResourceArn] }),
    );

    // API Gateway checks the token, so a call without one never starts the function.
    const gateway = new HttpApi(this, "Gateway", {
      createDefaultStage: false,
      defaultAuthorizer: new HttpUserPoolAuthorizer("Login", users, { userPoolClients: [webClient] }),
      corsPreflight: {
        allowOrigins: WEB_ORIGINS,
        allowMethods: [CorsHttpMethod.GET, CorsHttpMethod.POST],
        allowHeaders: ["authorization", "content-type"],
      },
    });
    gateway.addRoutes({
      path: "/{proxy+}",
      methods: [HttpMethod.GET, HttpMethod.POST],
      integration: new HttpLambdaIntegration("ApiIntegration", api),
    });
    const stage = gateway.addStage("Live", {
      stageName: "$default",
      autoDeploy: true,
      throttle: { rateLimit: 10, burstLimit: 20 },
    });
    new CfnOutput(this, "ApiUrl", { value: stage.url });
  }
}
