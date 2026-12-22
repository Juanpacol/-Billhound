#!/bin/sh
# Checks that a commit subject or PR title is "AB#<number>: <description>".
# Usage: check-commit-msg.sh "<subject>" [expected ticket number]
if ! printf '%s\n' "$1" | LC_ALL=C grep -Eq '^AB#[1-9][0-9]*: [^[:space:]]'; then
  echo "Invalid subject: $1" >&2
  echo "Expected: AB#<number>: <description>   e.g. AB#12: Add invoice upload endpoint" >&2
  exit 1
fi
if [ -n "$2" ]; then
  case "$1" in
    "AB#$2: "*) ;;
    *) echo "Ticket does not match the branch (AB#$2): $1" >&2; exit 1 ;;
  esac
fi
