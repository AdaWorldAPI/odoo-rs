#!/usr/bin/env bash
# Value parity of od-edit: Odoo and od-edit make the same changes to draft
# invoices in two clones of one database, then what was made and refused and
# every table are compared. Exits 1 on a difference.
#
# usage: scripts/oracle/edit_parity.sh [invoices] [seed]     (see lib.sh)
#
# With EDIT_NEAR=compare od-edit reads from lance-graph's lanes what nobody wrote,
# and compares each of these answers with PostgreSQL's.
# With EDIT_KEPT=compare it does so with what it keeps of the models and rights.
# With EDIT_RECORD what od-edit asked is written to that file, for
# pick_actions.py.
source "$(dirname "$0")/lib.sh"
export ORACLE="$here" EDIT_CASES="${1:-100}" EDIT_SEED="${2:-$RANDOM}"
echo "seed $EDIT_SEED"
install_base account
odoo_shell "${run}_base" "$here/edit_seed.py" >"$work/seed.log" 2>&1 || true
EDIT_SEEDED="$(sed -n 's/^SEEDED //p' "$work/seed.log")"
[ -n "$EDIT_SEEDED" ] || { tail -20 "$work/seed.log" >&2; exit 1; }
export EDIT_SEEDED
# The user of EDIT_USER, whom Odoo acts as too.
acts="$("$ODOO_PY" -c 'import json, sys; print(json.loads(sys.argv[1])["user"] or 1)' "$EDIT_SEEDED")"
clone "${run}_base" "${run}_odoo"
clone "${run}_base" "${run}_rust"
odoo_shell "${run}_odoo" "$here/edit_odoo.py" >"$work/odoo.log" 2>&1 || true
grep "^PRESSED" "$work/odoo.log" || true
grep "^EDITED" "$work/odoo.log" || { tail -20 "$work/odoo.log" >&2; exit 1; }
sed -n 's/^EDIT //p' "$work/odoo.log" >"$work/edits.ndjson"
build_editor
status=0
edit "${run}_rust" "$work/edits.ndjson" --take-back-ids --offline ${EDIT_NEAR:+"--near=$EDIT_NEAR"} ${EDIT_KEPT:+"--kept=$EDIT_KEPT"} ${EDIT_RECORD:+--record "$EDIT_RECORD"} >"$work/rust.log"
"$ODOO_PY" "$here/edit_outcomes.py" "$work/edits.ndjson" "$work/rust.log" || status=1
"$ODOO_PY" "$here/tables.py" "${run}_odoo" "${run}_rust" || status=1
exit "$status"
