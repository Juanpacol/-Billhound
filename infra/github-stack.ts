import { Stack, type StackProps } from "aws-cdk-lib";
import { Effect, OidcProviderNative, PolicyStatement, Role, WebIdentityPrincipal } from "aws-cdk-lib/aws-iam";
import type { Construct } from "constructs";

const HOST = "token.actions.githubusercontent.com";
// GitHub adds the owner and repository ids, so a new repository with the same name gets no access.
const REPOSITORY = "repo:Juanpacol@121896353/-Billhound@1507724186";

/** Lets GitHub Actions use AWS without stored keys. A person deploys it, never GitHub. */
export class GithubStack extends Stack {
  constructor(scope: Construct, id: string, props: StackProps) {
    super(scope, id, props);

    const provider = new OidcProviderNative(this, "Provider", {
      url: `https://${HOST}`,
      clientIds: ["sts.amazonaws.com"],
    });
    const trust = (subject: string) =>
      new WebIdentityPrincipal(provider.oidcProviderArn, {
        StringEquals: {
          [`${HOST}:aud`]: "sts.amazonaws.com",
          [`${HOST}:sub`]: `${REPOSITORY}:${subject}`,
        },
      });

    // Only main can deploy. The CDK bootstrap roles hold the real permissions.
    const deployRole = new Role(this, "DeployRole", {
      roleName: "billhound-github-deploy",
      assumedBy: trust("ref:refs/heads/main"),
    });
    deployRole.addToPolicy(
      new PolicyStatement({
        effect: Effect.ALLOW,
        actions: ["sts:AssumeRole"],
        resources: ["deploy", "file-publishing", "lookup"].map(
          (name) => `arn:aws:iam::${this.account}:role/cdk-hnb659fds-${name}-role-${this.account}-${this.region}`,
        ),
      }),
    );

    // The migrations run after each deploy. This account has only our database.
    deployRole.addToPolicy(
      new PolicyStatement({
        effect: Effect.ALLOW,
        actions: ["dsql:DbConnectAdmin"],
        resources: [`arn:aws:dsql:${this.region}:${this.account}:cluster/*`],
      }),
    );

    // The web app is uploaded after each deploy. This account has only our app.
    deployRole.addToPolicy(
      new PolicyStatement({
        effect: Effect.ALLOW,
        actions: ["amplify:CreateDeployment", "amplify:StartDeployment", "amplify:GetJob"],
        resources: [`arn:aws:amplify:${this.region}:${this.account}:apps/*`],
      }),
    );

    // Pull requests can only read the templates of our stacks, to show the diff.
    new Role(this, "DiffRole", {
      roleName: "billhound-github-diff",
      assumedBy: trust("pull_request"),
    }).addToPolicy(
      new PolicyStatement({
        effect: Effect.ALLOW,
        actions: ["cloudformation:DescribeStacks", "cloudformation:GetTemplate"],
        resources: ["Billhound", "BillhoundGithub"].map(
          (name) => `arn:aws:cloudformation:${this.region}:${this.account}:stack/${name}/*`,
        ),
      }),
    );
  }
}
