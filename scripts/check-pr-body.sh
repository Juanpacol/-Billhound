#!/bin/sh
# Checks that a pull request body follows .github/pull_request_template.md.
# Usage: check-pr-body.sh "<body>" [expected ticket number]
body=$(printf '%s' "$1" | tr -d '\r' | perl -0pe 's/<!--.*?-->//gs')
status=0

# Prints the text between "## <name>" and the next "## " heading.
section() {
  printf '%s\n' "$body" | awk -v head="## $1" '/^## /{on = ($0 == head); next} on'
}

for name in "What" "How to test" "Ticket"; do
  if ! section "$name" | grep -q '[^[:space:]]'; then
    echo "PR description: section \"## $name\" is missing or empty." >&2
    status=1
  fi
done

# Azure Boards rewrites AB#12 as the link [AB#12](url).
number=${2:-'[1-9][0-9]*'}
if ! section "Ticket" | grep -Eq "Closed \[?AB#$number([^0-9]|$)"; then
  echo "PR description: \"## Ticket\" must contain Closed AB#${2:-<number>}." >&2
  status=1
fi
exit $status
