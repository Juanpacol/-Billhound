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

# Without a user story, the section says None.
if [ -n "$2" ]; then expected="AB#$2"; else expected=None; fi
if ! section "Ticket" | grep -Eq "$expected([^0-9]|$)"; then
  echo "PR description: \"## Ticket\" must contain $expected." >&2
  status=1
fi
exit $status
