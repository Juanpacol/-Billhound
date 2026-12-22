#!/bin/sh
# Checks that a branch is "AB-<number>-<short-title>" and prints the ticket number.
# Usage: check-branch-name.sh "<branch>"
if ! printf '%s\n' "$1" | LC_ALL=C grep -Eq '^AB-[1-9][0-9]*-[a-z0-9]+(-[a-z0-9]+)*$'; then
  echo "Invalid branch name: $1" >&2
  echo "Expected: AB-<number>-<short-title>   e.g. AB-12-add-invoice-upload" >&2
  exit 1
fi
number=${1#AB-}
echo "${number%%-*}"
