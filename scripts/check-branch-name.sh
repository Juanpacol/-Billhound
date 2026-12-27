#!/bin/sh
# Checks that a branch is "<short-title>" or "AB-<number>-<short-title>".
# Prints the ticket number, or nothing if the branch has none.
# Usage: check-branch-name.sh "<branch>"
if ! printf '%s\n' "$1" | LC_ALL=C grep -Eq '^(AB-[1-9][0-9]*-)?[a-z0-9]+(-[a-z0-9]+)+$'; then
  echo "Invalid branch name: $1" >&2
  echo "Expected: add-message-warning, or AB-12-add-message-warning with a user story" >&2
  exit 1
fi
case "$1" in
  AB-*) number=${1#AB-}; echo "${number%%-*}" ;;
esac
