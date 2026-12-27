Delete Billhound from AWS

This guide deletes the whole project and stops its charges. It cannot be undone. You lose the invoices, the decisions, the users and the public address of the web app. The code stays on GitHub.

You need the AWS CLI with an administrator login, and the GitHub CLI. Run all the steps in the same terminal, in this order, because later steps use names that the first one saves.

1. Check the account and save the names

```
export AWS_REGION=us-east-1
aws sts get-caller-identity
id() { aws cloudformation describe-stack-resources --stack-name Billhound --query "StackResources[?ResourceType=='$1'].PhysicalResourceId" --output text; }
BUCKET=$(id AWS::S3::Bucket)
USERS=$(id AWS::Cognito::UserPool)
DATABASE=$(id AWS::DSQL::Cluster)
echo "$BUCKET | $USERS | $DATABASE"
```

Stop here if the account is not the right one, or if one of the three names is empty.

2. Stop the deploys

Without this, the next merge to main creates everything again.

```
gh workflow disable infra.yml
```

3. Delete the main stack

The database is protected from deletion, so turn that off first. The wait commands stop until each change ends, which can take several minutes.

```
aws dsql update-cluster --identifier "$DATABASE" --no-deletion-protection-enabled
aws dsql wait cluster-active --identifier "$DATABASE"
aws cloudformation delete-stack --stack-name Billhound
aws cloudformation wait stack-delete-complete --stack-name Billhound
```

If the wait fails, open the stack in the CloudFormation console. The Events tab says what could not be deleted. Fix that and run the last two commands again.

4. Delete what AWS keeps

The stack leaves the PDFs and the users on purpose, so nobody loses them by accident. It also leaves the logs of a small function that CDK added.

```
aws s3 rb "s3://$BUCKET" --force
aws cognito-idp delete-user-pool --user-pool-id "$USERS"
aws logs describe-log-groups --log-group-name-prefix /aws/lambda/Billhound- --query 'logGroups[].logGroupName' --output text
```

The last command shows the name of each log group. Delete each one with this command.

```
aws logs delete-log-group --log-group-name NAME
```

5. Delete the access of GitHub

```
aws cloudformation delete-stack --stack-name BillhoundGithub
aws cloudformation wait stack-delete-complete --stack-name BillhoundGithub
```

6. Delete the CDK tools

Do this only if no other project in this account uses CDK. In the S3 console, empty the bucket that starts with cdk-hnb659fds-assets. Use the console, because this bucket also keeps old versions of each file. Then delete the stack and the bucket.

```
aws cloudformation delete-stack --stack-name CDKToolkit
aws cloudformation wait stack-delete-complete --stack-name CDKToolkit
aws s3 ls
```

If the bucket is still in the list, delete it in the S3 console.

7. Check that nothing is left

Each command must show nothing about Billhound.

```
aws cloudformation describe-stacks --query 'Stacks[].StackName'
aws s3 ls
aws dsql list-clusters
aws cognito-idp list-user-pools --max-results 60
aws amplify list-apps --query 'apps[].name'
aws logs describe-log-groups --query 'logGroups[].logGroupName'
aws ssm describe-parameters --query 'Parameters[].Name'
```

Look at the Billing console two days later, because charges arrive late. Keep the budget alert until a full month ends at zero.
