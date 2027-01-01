#!/usr/bin/env bash
# Parity of sending an invoice: Odoo and od-edit send the invoices of a database in two
# clones of it, then every table and the electronic invoices are compared. The mails stay
# in the queue. Exits 1 on a difference.
#
# usage: scripts/oracle/send_parity.sh <database with moves> <its filestore> [seed]     (see lib.sh)
# SEND_USER is the id of who sends, by default 2.
source "$(dirname "$0")/lib.sh"
export ORACLE="$here" SEND_SEED="${3:-$RANDOM}" SEND_USER="${SEND_USER:-2}"
echo "seed $SEND_SEED"
clone "$1" "${run}_base"
# The address of a move in a mail has a text by chance: here it has one already.
psql -d "${run}_base" -qc "UPDATE account_move SET access_token = md5(id::text) WHERE access_token IS NULL"
# Most have an address for a mail, and some one for a letter.
psql -d "${run}_base" -q <<'SQL'
UPDATE res_partner SET email = 'p' || id || '@example.com', email_normalized = 'p' || id || '@example.com'
 WHERE email IS NULL AND id % 5 <> 0;
UPDATE res_partner SET street = COALESCE(street, 'Way ' || id), zip = COALESCE(zip, '1000'), city = COALESCE(city, 'Town'),
       country_id = COALESCE(country_id, (SELECT id FROM res_country WHERE code = 'BE'))
 WHERE id % 3 = 0;
-- A PDF is refused here when its font lacks a letter, as of a state of Japan.
UPDATE res_country_state SET name = code WHERE name ~ '[⺀-￿]';
SQL
mkdir -p "$work/data/filestore"
for side in odoo rust; do
  clone "${run}_base" "${run}_$side"
  cp -r "$(cd "$2" && pwd -P)" "$work/data/filestore/${run}_$side"
done
odoo_shell "${run}_odoo" "$here/send_odoo.py" --data-dir "$work/data" >"$work/odoo.log" 2>&1 || true
grep "^SENT" "$work/odoo.log" || { tail -20 "$work/odoo.log" >&2; exit 1; }
sed -n 's/^EDIT //p' "$work/odoo.log" >"$work/edits.ndjson"
build_editor
status=0
acts="$SEND_USER"
edit "${run}_rust" "$work/edits.ndjson" --offline --take-back-ids --filestore "$work/data/filestore/${run}_rust" >"$work/rust.log"
"$ODOO_PY" "$here/edit_outcomes.py" "$work/edits.ndjson" "$work/rust.log" || status=1
TABLES_FILES="$work/data/filestore" "$ODOO_PY" "$here/tables.py" "${run}_odoo" "${run}_rust" || status=1
[ -z "${SEND_KEEP:-}" ] || cp -r "$work/data/filestore/${run}_rust" "$work/rust.log" "$work/odoo.log" "$SEND_KEEP/"
exit "$status"
