#!/usr/bin/env bash
# Value parity of posting: Odoo and od-edit post the same drafts in two clones
# of one database, then every refusal and every table is compared. Exits 1 on a
# difference.
#
# usage: scripts/oracle/posting_parity.sh [account|l10n_de]     (see lib.sh)
source "$(dirname "$0")/lib.sh"
install_base "${1:-account}"
clone "${run}_base" "${run}_seed"
odoo_shell "${run}_seed" "$here/posting_seed.py" >"$work/seed.log" 2>&1 || true
sed -n 's/^PLAN //p' "$work/seed.log" >"$work/plan.json"
[ -s "$work/plan.json" ] || { tail -20 "$work/seed.log" >&2; exit 1; }
clone "${run}_seed" "${run}_odoo"
clone "${run}_seed" "${run}_rust"
PLAN="$work/plan.json" odoo_shell "${run}_odoo" "$here/posting_odoo.py" >"$work/odoo.log" 2>&1
sed -n 's/^EDIT //p' "$work/odoo.log" >"$work/posts.ndjson"
[ -s "$work/posts.ndjson" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
build_editor
edit "${run}_rust" "$work/posts.ndjson" --take-back-ids >"$work/rust.log"
status=0
"$ODOO_PY" "$here/edit_outcomes.py" "$work/posts.ndjson" "$work/rust.log" || status=1
"$ODOO_PY" "$here/tables.py" "${run}_odoo" "${run}_rust" || status=1
exit "$status"
