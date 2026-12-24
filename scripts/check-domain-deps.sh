#!/bin/sh
# Fails if the domain crate uses a library outside the allowed list, so AWS,
# SQL and HTTP stay out of it. Think twice before adding a name here.
allowed="chrono thiserror uuid"

cd "$(dirname "$0")/../app/backend" || exit 1
tree=$(cargo tree --locked -p billhound-domain --depth 1 --prefix none --target all) || exit 1

status=0
for name in $(printf '%s\n' "$tree" | awk 'NR > 1 && $2 ~ /^v/ {print $1}'); do
  case " $allowed " in
    *" $name "*) ;;
    *)
      echo "The domain cannot depend on $name. Allowed: $allowed." >&2
      status=1
      ;;
  esac
done
exit $status
