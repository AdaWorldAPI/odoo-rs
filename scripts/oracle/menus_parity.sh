#!/usr/bin/env bash
# Parity of the ways through the pages: the lists that Odoo's menu has for five users, and
# those of od-web, with their captions, columns, lines and links. Exits 1 on a difference.
#
# usage: scripts/oracle/menus_parity.sh <database with moves>     (see lib.sh)
source "$(dirname "$0")/lib.sh"
clone "$1" "${run}_menus"
ORACLE="$here" odoo_shell "${run}_menus" "$here/menus_odoo.py" >"$work/odoo.log" 2>&1 || { tail -20 "$work/odoo.log" >&2; exit 1; }
sed -n 's/^.*MENUS {/{/p' "$work/odoo.log" >"$work/menus.ndjson"
[ -s "$work/menus.ndjson" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
(cd "$root" && cargo build -q -p od-web --example local)
status=0
for user in $(sed 's/^{"user": \([0-9]*\).*/\1/' "$work/menus.ndjson"); do
  "${CARGO_TARGET_DIR:-$root/target}/debug/examples/local" "$(connection "${run}_menus")" "$user" >"$work/cookie" 2>"$work/web.log" &
  web=$!
  for _ in $(seq 100); do [ -s "$work/cookie" ] && break; sleep 0.2; done
  sleep 1
  "$ODOO_PY" "$here/menus_pages.py" "$work/menus.ndjson" "$root/crates/od-web/data/pages.conf" "$user" "$(cat "$work/cookie")" http://127.0.0.1:8099 ||
    { status=1; tail -5 "$work/web.log" >&2; }
  kill "$web"; wait "$web" 2>/dev/null || true
done
exit "$status"
