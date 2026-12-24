#!/usr/bin/env bash
# Value parity of od-edit: Odoo and od-edit make the same changes to draft
# invoices in two clones of one database, then what was made and refused and
# every table are compared. Exits 1 on a difference.
#
# usage: scripts/oracle/edit_parity.sh [invoices] [seed]     (see lib.sh)
source "$(dirname "$0")/lib.sh"
export ORACLE="$here" EDIT_CASES="${1:-100}" EDIT_SEED="${2:-$RANDOM}"
echo "seed $EDIT_SEED"
install_base account
odoo_shell "${run}_base" "$here/edit_seed.py" >"$work/seed.log" 2>&1 || true
EDIT_SEEDED="$(sed -n 's/^SEEDED //p' "$work/seed.log")"
[ -n "$EDIT_SEEDED" ] || { tail -20 "$work/seed.log" >&2; exit 1; }
export EDIT_SEEDED
clone "${run}_base" "${run}_odoo"
clone "${run}_base" "${run}_rust"
odoo_shell "${run}_odoo" "$here/edit_odoo.py" >"$work/odoo.log" 2>&1
grep "^EDITED" "$work/odoo.log" || { tail -20 "$work/odoo.log" >&2; exit 1; }
sed -n 's/^EDIT //p' "$work/odoo.log" >"$work/edits.ndjson"
minor="$("$ODOO_PY" -c 'import sys; print(sys.version_info[1])')"
(cd "$root" && cargo build -q -p od-invoice)
status=0
"${CARGO_TARGET_DIR:-$root/target}/debug/od-edit" --take-back-ids "$(connection "${run}_rust")" 1 "$minor" "$work/edits.ndjson" >"$work/rust.log" || true
"$ODOO_PY" "$here/edit_outcomes.py" "$work/edits.ndjson" "$work/rust.log" || status=1
# And the invoices it must refuse, each for its own reason.
sed -n 's/^LEAVE \["\(.*\)", \([0-9]*\)\]$/\2\t\1/p' "$work/seed.log" >"$work/leave.tsv"
cut -f1 "$work/leave.tsv" | sed 's/.*/[&, {"ref": "changed"}, []]/' >"$work/leave.ndjson"
"${CARGO_TARGET_DIR:-$root/target}/debug/od-edit" --take-back-ids "$(connection "${run}_rust")" 1 "$minor" "$work/leave.ndjson" >"$work/leave.log" || true
while IFS=$'\t' read -r id what; do
  grep -qF "$id"$'\t'"unsupported: an invoice $what (move $id)" "$work/leave.log" || { echo "not refused: $what"; status=1; }
done <"$work/leave.tsv"
echo "$(wc -l <"$work/leave.tsv") invoices to refuse"
"$ODOO_PY" "$here/tables.py" "${run}_odoo" "${run}_rust" || status=1
exit "$status"
