#!/bin/sh
# Checks that a commit subject or PR title is "<Description>" or
# "AB#<number>: <Description>". The description starts with a capital letter,
# has two words or more and does not end with a period.
# Usage: check-commit-msg.sh "<subject>" [expected ticket number]
text=$(printf '%s\n' "$1" | LC_ALL=C sed -E 's/^AB#[1-9][0-9]*: //')
if ! printf '%s\n' "$text" | LC_ALL=C grep -Eq '^[A-Z][^[:space:]]* .*[^.[:space:]]$' ||
  printf '%s\n' "$text" | grep -Eiq '^AB(#|-?[0-9])'; then
  echo "Invalid subject: $1" >&2
  echo "Expected: Add message warning, or AB#12: Add message warning with a user story" >&2
  exit 1
fi
if [ -n "$2" ]; then
  case "$1" in
    "AB#$2: "*) ;;
    *) echo "Ticket does not match the branch (AB#$2): $1" >&2; exit 1 ;;
  esac
fi
