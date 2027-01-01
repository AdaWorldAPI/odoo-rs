#!/usr/bin/env bash
# Parity of the windows in which Odoo asks how a move is paid, how it is reversed and how
# an invoice is sent: each is opened from every move, and somebody changes fields, one after the other.
# Compared is what each `onchange` gives, or raises. Exits 1 on a difference.
#
# usage: scripts/oracle/window_parity.sh <database with moves> [seed]     (see lib.sh)
source "$(dirname "$0")/lib.sh"
export ORACLE="$here" WINDOW_SEED="${2:-$RANDOM}"
echo "seed $WINDOW_SEED"
clone "$1" "${run}_moves"
odoo_shell "${run}_moves" "$here/window_odoo.py" >"$work/odoo.log" 2>&1 || true
sed -n 's/^.*DEFINED {/{/p' "$work/odoo.log" >"$work/defined.json"
sed -n 's/^.*ASKED \[/[/p' "$work/odoo.log" >"$work/odoo.ndjson"
grep "^WINDOWS" "$work/odoo.log" && [ -s "$work/odoo.ndjson" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
# With the arguments as Odoo's side had them.
"$ODOO_PY" -c 'import json, sys
for line in sys.stdin:
    name, ids, _, _, given, on = json.loads(line)
    print(json.dumps([name, ids, given, on]))' <"$work/odoo.ndjson" >"$work/asked.ndjson"
build_editor
"$editor" --ask --offline "$(connection "${run}_moves")" 1 "$minor" "$work/asked.ndjson" >"$work/rust.ndjson" ||
  [ $? -eq 1 ]
"$ODOO_PY" "$here/method_outcomes.py" "$root/odoo.toml" "$work/defined.json" \
  "$work/odoo.ndjson" "$work/rust.ndjson"
