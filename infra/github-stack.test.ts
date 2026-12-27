import assert from "node:assert/strict";
import { test } from "node:test";
import { App } from "aws-cdk-lib";
import { Template } from "aws-cdk-lib/assertions";
import { GithubStack } from "./github-stack.ts";

const template = Template.fromStack(new GithubStack(new App(), "BillhoundGithub", {}));

function trustOf(roleName: string) {
  const [role] = Object.values(template.findResources("AWS::IAM::Role", { Properties: { RoleName: roleName } }));
  assert.ok(role);
  const statements = role.Properties.AssumeRolePolicyDocument.Statement;
  assert.equal(statements.length, 1);
  return statements[0].Condition;
}

const trustFor = (subject: string) => ({
  StringEquals: {
    "token.actions.githubusercontent.com:aud": "sts.amazonaws.com",
    "token.actions.githubusercontent.com:sub": `repo:Juanpacol@121896353/-Billhound@1507724186:${subject}`,
  },
});

test("only the main branch can use the deploy role", () => {
  assert.deepEqual(trustOf("billhound-github-deploy"), trustFor("ref:refs/heads/main"));
});

test("the deploy role can only deploy, connect to the database and publish the web app", () => {
  const policies = Object.entries(template.findResources("AWS::IAM::Policy"));
  const deploy = policies.find(([id]) => id.startsWith("DeployRole"));
  assert.ok(deploy);
  assert.deepEqual(
    deploy[1].Properties.PolicyDocument.Statement.map((s: { Action: string | string[] }) => s.Action),
    [
      "sts:AssumeRole",
      "dsql:DbConnectAdmin",
      ["amplify:CreateDeployment", "amplify:StartDeployment", "amplify:GetJob"],
    ],
  );
});

test("pull requests can only read stack templates", () => {
  assert.deepEqual(trustOf("billhound-github-diff"), trustFor("pull_request"));
  const policies = Object.entries(template.findResources("AWS::IAM::Policy"));
  const diff = policies.find(([id]) => id.startsWith("DiffRole"));
  assert.ok(diff);
  assert.deepEqual(
    diff[1].Properties.PolicyDocument.Statement.map((s: { Action: string[] }) => s.Action),
    [["cloudformation:DescribeStacks", "cloudformation:GetTemplate"]],
  );
});
