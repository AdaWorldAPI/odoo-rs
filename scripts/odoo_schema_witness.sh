#!/usr/bin/env bash
# odoo_schema_witness.sh — regenerate the PostgreSQL schema witness for the
# value-parity oracle.
#
# Odoo itself installs a module into an empty database, and the resulting
# column catalogue (information_schema.columns, public schema) is written as a
# TSV. That file is the LEGACY side of value parity: what Odoo really persists,
# independent of anything odoo-rs lifts. Nothing in odoo-rs writes it by hand.
#
# Usage:
#   ODOO_SRC=/path/to/odoo ODOO_PY=/path/to/venv/bin/python \
#   PGHOST=/tmp PGPORT=5433 PGUSER=odoo \
#     scripts/odoo_schema_witness.sh [module] [out-prefix]
#
#   module      Odoo module to install (default: account)
#   out-prefix  output path prefix (default: data/<module>.<odoo-short-sha>)
#
# Writes <out-prefix>.pg_columns.tsv and <out-prefix>.pg_columns.provenance.json.
# Requirements: an Odoo checkout whose module closure is present, a Python with
# Odoo's requirements, and a PostgreSQL role that may create databases (Odoo
# refuses to run as the `postgres` superuser).
set -euo pipefail

module="${1:-account}"
: "${ODOO_SRC:?set ODOO_SRC to an Odoo checkout}"
: "${ODOO_PY:?set ODOO_PY to a python with Odoo requirements}"
: "${PGHOST:?}" "${PGPORT:?}" "${PGUSER:?}"

sha="$(git -C "$ODOO_SRC" rev-parse HEAD)"
prefix="${2:-data/${module}.${sha:0:8}}"
db="witness_${module}_$$"
psql_q() { psql -h "$PGHOST" -p "$PGPORT" -U "$PGUSER" -d "$db" -XAt "$@"; }

cleanup() { dropdb -h "$PGHOST" -p "$PGPORT" -U "$PGUSER" --if-exists "$db" || true; }
trap cleanup EXIT

(cd "$ODOO_SRC" && "$ODOO_PY" ./odoo-bin \
    --addons-path=addons,odoo/addons \
    -d "$db" --db_host "$PGHOST" --db_port "$PGPORT" --db_user "$PGUSER" \
    -i "$module" --stop-after-init --log-level=warn)

# Odoo exits 0 even when a module fails to load; require it to be installed.
state="$(psql_q -c "select state from ir_module_module where name = '$module'")"
[ "$state" = "installed" ] || { echo "module $module state=$state" >&2; exit 1; }

{
  printf 'table\tcolumn\tdata_type\tis_nullable\tchar_max_length\n'
  psql_q -F $'\t' -c "
    select table_name, column_name, data_type, is_nullable,
           coalesce(character_maximum_length::text, '')
    from information_schema.columns
    where table_schema = 'public'
    order by table_name, ordinal_position"
} > "${prefix}.pg_columns.tsv"

modules_json="$(psql_q -c "
  select coalesce(json_agg(name order by name), '[]') from ir_module_module where state = 'installed'")"
tables="$(psql_q -c "
  select count(*) from information_schema.tables where table_schema = 'public' and table_type = 'BASE TABLE'")"
rows="$(($(wc -l < "${prefix}.pg_columns.tsv") - 1))"
pg_version="$(psql_q -c 'show server_version')"
demo="$(psql_q -c "select coalesce(bool_or(demo), false) from ir_module_module where state = 'installed'")"

cat > "${prefix}.pg_columns.provenance.json" <<JSON
{
  "source": "odoo",
  "source_commit": "${sha}",
  "source_license": "LGPL-3.0",
  "installed_module": "${module}",
  "demo_data": $([ "$demo" = t ] && echo true || echo false),
  "postgres_server_version": "${pg_version}",
  "query": "information_schema.columns where table_schema = 'public' order by table_name, ordinal_position",
  "tables": ${tables},
  "columns": ${rows},
  "installed_modules": ${modules_json},
  "generator": "scripts/odoo_schema_witness.sh"
}
JSON
echo "wrote ${prefix}.pg_columns.tsv (${rows} columns, ${tables} tables)"
