#!/usr/bin/env bash
# Parity of the access rules: which records each of nine users finds of every model with
# a class, in each of their companies, in Odoo and in od-edit with the lanes. Each answer
# of the lanes is compared with PostgreSQL's too. Exits 1 on a difference.
#
# usage: scripts/oracle/rules_parity.sh <database with moves>     (see lib.sh)
source "$(dirname "$0")/lib.sh"
clone "$1" "${run}_rules"
grep -v '^#' "$root/harvest/registry/models.tsv" | tail -n +2 | cut -f1 >"$work/models"
export RULES_MODELS="$work/models"
odoo_shell "${run}_rules" "$here/rules_odoo.py" >"$work/odoo.log" 2>&1
sed -n 's/^.*RULE \[/[/p' "$work/odoo.log" >"$work/odoo.ndjson"
[ -s "$work/odoo.ndjson" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
build_editor
"$ODOO_PY" "$here/rules_outcomes.py" split "$work/odoo.ndjson" "$work"
status=0
for asked in "$work"/user_*.ndjson; do
  user="$(basename "$asked" .ndjson)"; user="${user#user_}"
  "$editor" --ask --offline --near=compare --kept=compare "$(connection "${run}_rules")" "$user" "$minor" "$asked" \
    >"$work/rust_$user.ndjson" 2>"$work/near_$user" || [ $? -eq 1 ] || { cat "$work/near_$user" >&2; status=1; }
done
"$ODOO_PY" "$here/rules_outcomes.py" compare "$work/odoo.ndjson" "$work" || status=1
exit "$status"
