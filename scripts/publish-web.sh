#!/usr/bin/env bash
# Builds the web app with the addresses of the stack and publishes it on Amplify.
# Run npm ci in app/web first. The argument is the file that cdk deploy writes
# with --outputs-file.
set -euo pipefail

outputs=$(jq -e .Billhound "$1")
output() { jq -er ".$1" <<<"$outputs"; }

app=$(output WebAppId)
settings="VITE_API_URL=$(output ApiUrl)"
settings+=$'\n'"VITE_COGNITO_AUTHORITY=$(output LoginAuthority)"
settings+=$'\n'"VITE_COGNITO_CLIENT_ID=$(output WebClientId)"
settings+=$'\n'"VITE_COGNITO_DOMAIN=$(output LoginDomain)"

cd "$(dirname "$0")/../app/web"
echo "$settings" >.env.aws
npm run build -- --mode aws

folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
(cd dist && zip -qr "$folder/web.zip" .)

deployment=$(aws amplify create-deployment --app-id "$app" --branch-name main --output json)
job=$(jq -er .jobId <<<"$deployment")
curl -fsS --retry 3 --upload-file "$folder/web.zip" "$(jq -er .zipUploadUrl <<<"$deployment")"
aws amplify start-deployment --app-id "$app" --branch-name main --job-id "$job" >/dev/null

for _ in {1..60}; do
  status=$(aws amplify get-job --app-id "$app" --branch-name main --job-id "$job" --query job.summary.status --output text)
  case $status in
    SUCCEED)
      echo "Published on $(output WebUrl)"
      exit 0
      ;;
    FAILED | CANCELLED) break ;;
  esac
  sleep 5
done
echo "Amplify did not publish the web app. The last status is $status." >&2
exit 1
