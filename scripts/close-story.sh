#!/bin/sh
# Sets an Azure Boards user story to Closed.
# Usage: close-story.sh <ticket number>, with AZURE_BOARDS_TOKEN set.
if [ -z "$AZURE_BOARDS_TOKEN" ]; then
  echo "The AZURE_BOARDS_TOKEN secret is not set." >&2
  exit 1
fi

# An expired token gets a sign-in page with status 203, so only 200 counts.
code=$(curl -sS -o /dev/null -w '%{http_code}' -X PATCH \
  -u ":$AZURE_BOARDS_TOKEN" \
  -H 'Content-Type: application/json-patch+json' \
  -d '[{"op":"add","path":"/fields/System.State","value":"Closed"}]' \
  "https://dev.azure.com/juanpabloorg/_apis/wit/workitems/$1?api-version=7.1")

if [ "$code" != 200 ]; then
  echo "Could not close AB#$1: Azure DevOps answered $code." >&2
  exit 1
fi
echo "Closed AB#$1."
