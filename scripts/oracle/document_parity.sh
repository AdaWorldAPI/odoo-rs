#!/usr/bin/env bash
# Parity of the document of a move: Odoo and `od-edit --ask` render each move of
# a database as HTML, as an invoice and as a proforma, in two clones of it.
# Compared is every character but one thing: the address of a bundle of styles or
# scripts has in it when the files of Odoo's server were changed. A document that
# od-edit refuses is counted with its reason. Exits 1 on a difference.
#
# usage: scripts/oracle/document_parity.sh <database with moves> <its filestore>
# DOCUMENT_LANGUAGES=1 gives the moves customers in all languages first.
# DOCUMENT_MAILS=1 compares the mails that the moves are sent with instead: the
# language, the subject, the text, the sender, and whom they go to.
# DOCUMENT_XML=1 adds invoices of companies and customers of many countries and
# compares the electronic invoice of each move in every format, to the byte.
# DOCUMENT_PDF=1 compares the documents that Odoo prints, and prints them: every
# letter of the HTML has to be in the PDF (needs pdftotext).
# DOCUMENT_RECEIPTS=1 compares the receipts of the payments instead.
# DOCUMENT_BUTTONS=1 compares which buttons the form of each move has instead, and its payments.
# DOCUMENT_USER is the login of who asks, but not for mails, of
# whom Odoo then checks what may be read. The user is let into every company.
source "$(dirname "$0")/lib.sh"
# Odoo keeps the files of a database below its name, and may add to them.
filestore="$work/data/filestore/all"
mkdir -p "${filestore%/*}"
cp -r "$(cd "$2" && pwd -P)" "$filestore"
from="$1"
if [ -n "${DOCUMENT_LANGUAGES:-}" ]; then
  from="${run}_base"
  clone "$1" "$from"
  ln -s all "$work/data/filestore/$from"
  odoo_shell "$from" "$here/document_languages.py" --data-dir "$work/data" >"$work/languages.log" 2>&1
  tail -1 "$work/languages.log"
fi
if [ -n "${DOCUMENT_XML:-}" ]; then
  clone "$from" "${run}_xml"
  from="${run}_xml"
  odoo_shell "$from" "$here/xml_seed.py" >"$work/seed.log" 2>&1
  # Some invoices may be refused, but not all of them.
  grep -E 'SEEDED [1-9]' "$work/seed.log" || { tail -20 "$work/seed.log" >&2; exit 1; }
fi
acts=1
if [ -n "${DOCUMENT_USER:-}" ]; then
  [ "$from" != "$1" ] || { clone "$1" "${run}_users"; from="${run}_users"; }
  acts="$(psql -d "$from" -XAtq -v login="$DOCUMENT_USER" <<<"
    INSERT INTO res_company_users_rel (cid, user_id) SELECT c.id, u.id FROM res_company c, res_users u
      WHERE u.login = :'login' ON CONFLICT DO NOTHING;
    SELECT id FROM res_users WHERE login = :'login' AND active")"
  : "${acts:?no such user}"
fi
clone "$from" "${run}_odoo"
clone "$from" "${run}_rust"
ln -s all "$work/data/filestore/${run}_odoo"
export DOCUMENTS="$work/odoo.ndjson" ASK="$work/asked.ndjson"
kind=document outcomes=document
[ -z "${DOCUMENT_PDF:-}" ] || export PRINTS="$work/prints.ndjson"
[ -z "${DOCUMENT_MAILS:-}" ] || kind=mail outcomes=mail
[ -z "${DOCUMENT_XML:-}" ] || kind=xml outcomes=mail
[ -z "${DOCUMENT_BUTTONS:-}" ] || kind=buttons outcomes=mail
export ORACLE="$here"
odoo_shell "${run}_odoo" "$here/${kind}_odoo.py" --data-dir "$work/data" >"$work/odoo.log" 2>&1
[ -s "$DOCUMENTS" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
(cd "$root" && cargo build -q --release -p od-invoice)
editor="${CARGO_TARGET_DIR:-$root/target}/release/od-edit"
minor="$("$ODOO_PY" -c 'import sys; print(sys.version_info[1])')"
"$editor" --ask --offline --filestore "$filestore" "$(connection "${run}_rust")" "$acts" "$minor" "$ASK" >"$work/rust.ndjson" ||
  [ $? -eq 1 ]
if [ -n "${DOCUMENT_PDF:-}" ]; then
  mkdir "$work/pdf"
  "$editor" --print "$work/pdf" "$PRINTS" >"$work/refused.tsv" || [ $? -eq 1 ]
  "$ODOO_PY" "$here/document_print.py" "$PRINTS" "$work/pdf" "$work/refused.tsv" "${DOCUMENT_KEEP:-}"
fi
"$ODOO_PY" "$here/${outcomes}_outcomes.py" "$ASK" "$DOCUMENTS" "$work/rust.ndjson"
