#!/bin/sh
# Prints each HTML file in fixtures to a PDF with Google Chrome. Run it after
# changing an HTML file. Set CHROME if Chrome is in another place.
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"

cd "$(dirname "$0")/../fixtures" || exit 1
profile=$(mktemp -d) || exit 1
trap 'rm -rf "$profile"' EXIT

for html in *.html; do
  "$chrome" --headless --user-data-dir="$profile" --no-pdf-header-footer \
    --print-to-pdf="${html%.html}.pdf" "file://$PWD/$html" 2>/dev/null || exit 1
done
