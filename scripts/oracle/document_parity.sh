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
clone "$from" "${run}_odoo"
clone "$from" "${run}_rust"
ln -s all "$work/data/filestore/${run}_odoo"
export DOCUMENTS="$work/odoo.ndjson" ASK="$work/asked.ndjson"
kind="${DOCUMENT_MAILS:+mail}"
kind="${kind:-document}"
odoo_shell "${run}_odoo" "$here/${kind}_odoo.py" --data-dir "$work/data" >"$work/odoo.log" 2>&1
[ -s "$DOCUMENTS" ] || { tail -20 "$work/odoo.log" >&2; exit 1; }
(cd "$root" && cargo build -q --release -p od-invoice)
editor="${CARGO_TARGET_DIR:-$root/target}/release/od-edit"
minor="$("$ODOO_PY" -c 'import sys; print(sys.version_info[1])')"
"$editor" --ask --filestore "$filestore" "$(connection "${run}_rust")" 1 "$minor" "$ASK" >"$work/rust.ndjson" ||
  [ $? -eq 1 ]
"$ODOO_PY" "$here/${kind}_outcomes.py" "$ASK" "$DOCUMENTS" "$work/rust.ndjson"
