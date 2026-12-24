import assert from "node:assert/strict";
import { test } from "node:test";
import { App } from "aws-cdk-lib";
import { Template } from "aws-cdk-lib/assertions";
import { BillhoundStack } from "./billhound-stack.ts";

test("the stack starts empty", () => {
  const stack = new BillhoundStack(new App(), "Billhound", {});
  assert.equal(Template.fromStack(stack).toJSON().Resources, undefined);
});
