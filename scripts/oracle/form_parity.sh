#!/usr/bin/env bash
# Parity of the form of a move, or with FORM_MODEL that of a payment, a contact or a product: new ones and some that are there are filled in and written
# by Odoo's own stand-in for its client and by od-edit, in two clones of a database, then
# what was refused and every table are compared. Exits 1 on a difference.
#
# With FORM_PEPPOL=peppol-answers a server answers whether a contact is in the Peppol network.
#
# usage: scripts/oracle/form_parity.sh <database> [cases] [seed]     (see lib.sh)
# FORM_GROUPS are the groups of who does it, by default those of an accountant. With
# FORM_RECORD what od-edit asked is written to that file, for pick_actions.py.
source "$(dirname "$0")/lib.sh"
export ORACLE="$here" FORM_CASES="${2:-60}" FORM_SEED="${3:-$RANDOM}"
export FORM_GROUPS="${FORM_GROUPS:-account.group_account_manager}"
echo "seed $FORM_SEED"
clone "$1" "${run}_base"
odoo_shell "${run}_base" "$here/form_user.py" >"$work/user.log" 2>&1 || true
acts="$(sed -n 's/^.*USER //p' "$work/user.log")"
[ -n "$acts" ] || { tail -20 "$work/user.log" >&2; exit 1; }
export FORM_USER="$acts"
for side in odoo rust; do clone "${run}_base" "${run}_$side"; done
odoo_shell "${run}_odoo" "$here/form_odoo.py" >"$work/odoo.log" 2>&1 || true
grep "^ASSERT" "$work/odoo.log" | cut -c1-300 || true
grep "^FILLED" "$work/odoo.log" || { tail -20 "$work/odoo.log" >&2; exit 1; }
sed -n 's/^EDIT //p' "$work/odoo.log" >"$work/edits.ndjson"
build_editor
status=0
edit "${run}_rust" "$work/edits.ndjson" "--${FORM_PEPPOL:-offline}" --take-back-ids ${FORM_RECORD:+--record "$FORM_RECORD"} >"$work/rust.log"
"$ODOO_PY" "$here/edit_outcomes.py" "$work/edits.ndjson" "$work/rust.log" || status=1
# The address of a move has a text by chance, and a value of a product a colour: what Odoo
# and od-edit draw differs.
for side in odoo rust; do
    psql -d "${run}_$side" -q <<'SQL'
UPDATE mail_mail SET body_html = replace(body_html, access_token, md5(account_move.id::text))
  FROM account_move WHERE strpos(body_html, access_token) > 0;
UPDATE account_move SET access_token = md5(id::text) WHERE access_token IS NOT NULL;
UPDATE product_template_attribute_value SET color = NULL WHERE color BETWEEN 1 AND 11;
SQL
done
"$ODOO_PY" "$here/tables.py" "${run}_odoo" "${run}_rust" || status=1
[ -z "${FORM_KEEP:-}" ] || cp "$work/edits.ndjson" "$work/rust.log" "$work/odoo.log" "$FORM_KEEP/"
exit "$status"
