#!/usr/bin/env bash
# Parity of the methods of a move that no action of od-edit reaches: Odoo and
# `od-edit --ask` call each on a move of every type and state, in two clones of
# one database, with the arguments of method_arguments.toml where it needs any.
# Compared are what it gives or raises and, with what it wrote, the rows of the
# moves and their items. Every call is taken back. Exits 1 on a difference.
#
# usage: scripts/oracle/method_parity.sh <database with moves>     (see lib.sh)
#
# Odoo signs the link that a customer gets with the name of the database too, so
# that both have the same name while they are used, one after the other.
source "$(dirname "$0")/lib.sh"
clone "$1" "${run}_moves"
clone "$1" "${run}_rust"
# Without a chart of accounts no partner has any, and a form refuses each. One
# partner is given those of the companies.
for db in "${run}_moves" "${run}_rust"; do
  psql -d "$db" -Xq -v ON_ERROR_STOP=1 -f "$here/partner_accounts.sql"
done
psql -d "${run}_moves" -XAtc \
  "select min(id) from account_move group by move_type, state order by 1" >"$work/moves"
"$ODOO_PY" "$here/method_cases.py" "$root/odoo.toml" \
  "$ODOO_SRC/addons/account/models/account_move.py" "$work/moves" >"$work/cases.ndjson"
export ASK="$work/cases.ndjson" ORACLE="$here"
odoo_shell "${run}_moves" "$here/method_odoo.py" >"$work/odoo.log" 2>&1
psql -d postgres -Xq -v ON_ERROR_STOP=1 \
  -c "ALTER DATABASE \"${run}_moves\" RENAME TO \"${run}_odoo\"" \
  -c "ALTER DATABASE \"${run}_rust\" RENAME TO \"${run}_moves\""
sed -n 's/^.*DEFINED {/{/p' "$work/odoo.log" >"$work/defined.json"
sed -n 's/^.*ASKED \[/[/p' "$work/odoo.log" >"$work/odoo.ndjson"
[ -s "$work/odoo.ndjson" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
# A debug build takes minutes for what deletes a move with many items.
(cd "$root" && cargo build -q --release -p od-invoice)
editor="${CARGO_TARGET_DIR:-$root/target}/release/od-edit"
minor="$("$ODOO_PY" -c 'import sys; print(sys.version_info[1])')"
# With the arguments as Odoo's side evaluated them.
"$ODOO_PY" -c 'import json, sys
for line in sys.stdin:
    name, ids, _, _, given, on = json.loads(line)
    print(json.dumps([name, ids, given, on]))' <"$work/odoo.ndjson" >"$work/asked.ndjson"
"$editor" --ask --offline "$(connection "${run}_moves")" 1 "$minor" "$work/asked.ndjson" >"$work/rust.ndjson" ||
  [ $? -eq 1 ]
"$ODOO_PY" "$here/method_outcomes.py" "$root/odoo.toml" "$work/defined.json" \
  "$work/odoo.ndjson" "$work/rust.ndjson"
