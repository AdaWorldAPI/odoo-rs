#!/usr/bin/env bash
# Makes the database `odoo` on the server of PGHOST, once.
set -euo pipefail
here="$(dirname "$0")"
made=0
python "$here/database.py" new || made=$?
if [ "$made" = 3 ]; then
  echo "there is a database odoo: nothing to do"
  exit 0
fi
[ "$made" = 0 ] || exit "$made"
odoo() {
  PGUSER=odoo PGPASSWORD="$ODOO_DB_PASSWORD" python /odoo/odoo-bin "$@" --addons-path=/odoo/addons,/odoo/odoo/addons \
    -d odoo_new --data-dir /tmp/odoo --log-level=warn
}
odoo -i account,l10n_de --without-demo=True --load-language=de_DE --stop-after-init
# A shell that reads a script ends with 0 whatever happened in it.
odoo shell --no-http <"$here/seed.py" | tee /tmp/seeded
grep -q '^SEEDED' /tmp/seeded
python "$here/database.py" done
echo "the database odoo is made"
