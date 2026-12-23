#!/usr/bin/env bash
# Value parity of od-posting: Odoo and od-post post the same drafts in two
# clones of one database, then every table is compared. Exits 1 on a difference.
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
build_poster
mapfile -t batches < <("$ODOO_PY" -c '
import json, sys
for _, ids in json.load(open(sys.argv[1])): print(",".join(map(str, ids)))' "$work/plan.json")
# Exit status 1 is expected: the plan has drafts that must be refused.
"$poster" "$(connection "${run}_rust")" 1 "${batches[@]}" >"$work/rust.log" || [ $? -eq 1 ]
"$ODOO_PY" "$here/posting_compare.py" "${run}_odoo" "${run}_rust" "$work/plan.json" "$work/odoo.log" "$work/rust.log"
