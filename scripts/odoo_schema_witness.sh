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
git_src() { git -c safe.directory='*' -C "$ODOO_SRC" "$@"; }

# The witness is labelled with $sha, so what Odoo executes must be that
# commit's content. A partial checkout is allowed (files of modules that are
# never installed may be absent), but nothing may differ from the commit:
#  1. no modified, added or untracked file;
#  2. every module manifest present, so Odoo sees the same available modules
#     and makes the same auto-install choices as on a full checkout;
#  3. after the install (below), every installed module and the core `odoo/`
#     package complete.
# Byte-code caches are not source (an Odoo checkout's .gitignore excludes them).
# --ignored as well: an ignored addon would be loaded by Odoo just the same.
changed="$(git_src status --porcelain --untracked-files=all --ignored \
  | grep -v '^ D ' | grep -Ev '^(\?\?|!!) (.*/)?__pycache__/([^/]+\.pyc)?$' || true)"
[ -z "$changed" ] || { printf 'ODOO_SRC differs from %s:\n%s\n' "$sha" "$changed" >&2; exit 1; }
missing_manifests="$(git_src ls-tree -r --name-only HEAD addons odoo/addons \
  | grep -E '^(addons|odoo/addons)/[^/]+/__manifest__\.py$' \
  | while read -r f; do [ -f "$ODOO_SRC/$f" ] || echo "$f"; done)"
[ -z "$missing_manifests" ] || { printf 'ODOO_SRC lacks manifests:\n%s\n' "$missing_manifests" >&2; exit 1; }
prefix="${2:-data/${module}.${sha:0:8}}"
db="witness_${module}_$$_$(date +%s)"
psql_q() { psql -h "$PGHOST" -p "$PGPORT" -U "$PGUSER" -d "$db" -XAt "$@"; }
stage="$(mktemp -d)"

# Create the database ourselves and fail on a name collision: Odoo continues on
# an existing database, and a leftover one would leak stale tables into the
# catalogue. Clean up only what this run created.
createdb -h "$PGHOST" -p "$PGPORT" -U "$PGUSER" "$db"
cleanup() { dropdb -h "$PGHOST" -p "$PGPORT" -U "$PGUSER" --if-exists "$db" || true; rm -rf "$stage"; }
trap cleanup EXIT

(cd "$ODOO_SRC" && PYTHONDONTWRITEBYTECODE=1 "$ODOO_PY" ./odoo-bin \
    --addons-path=addons,odoo/addons \
    -d "$db" --db_host "$PGHOST" --db_port "$PGPORT" --db_user "$PGUSER" \
    -i "$module" --stop-after-init --log-level=warn)

# Odoo exits 0 even when a module fails to load; require it to be installed.
state="$(psql_q -c "select state from ir_module_module where name = '$module'")"
[ "$state" = "installed" ] || { echo "module $module state=$state" >&2; exit 1; }

installed_dirs="$(psql_q -c "select name from ir_module_module where state = 'installed' order by name" \
  | while read -r m; do
      if [ -d "$ODOO_SRC/addons/$m" ]; then echo "addons/$m"; else echo "odoo/addons/$m"; fi
    done)"
incomplete="$(git_src status --porcelain --untracked-files=no -- odoo-bin odoo ':(exclude)odoo/addons' $installed_dirs)"
[ -z "$incomplete" ] || { printf 'installed code incomplete in ODOO_SRC:\n%s\n' "$incomplete" >&2; exit 1; }
absent="$(git_src status --porcelain | grep -c '^ D ' || true)"

{
  printf 'table\tcolumn\tdata_type\tis_nullable\tchar_max_length\n'
  psql_q -F $'\t' -c "
    select table_name, column_name, data_type, is_nullable,
           coalesce(character_maximum_length::text, '')
    from information_schema.columns
    where table_schema = 'public'
    order by table_name, ordinal_position"
} > "$stage/columns.tsv"

modules_json="$(psql_q -c "
  select coalesce(json_agg(name order by name), '[]') from ir_module_module where state = 'installed'")"
tables="$(psql_q -c "
  select count(*) from information_schema.tables where table_schema = 'public' and table_type = 'BASE TABLE'")"
rows="$(($(wc -l < "$stage/columns.tsv") - 1))"
pg_version="$(psql_q -c 'show server_version')"
demo="$(psql_q -c "select coalesce(bool_or(demo), false) from ir_module_module where state = 'installed'")"

cat > "$stage/provenance.json" <<JSON
{
  "source": "odoo",
  "source_commit": "${sha}",
  "source_license": "LGPL-3.0",
  "installed_module": "${module}",
  "demo_data": $([ "$demo" = t ] && echo true || echo false),
  "source_tree": "every installed module, the core package and all manifests match source_commit; ${absent} files of modules that were not installed are absent",
  "postgres_server_version": "${pg_version}",
  "query": "information_schema.columns where table_schema = 'public' order by table_name, ordinal_position",
  "tables": ${tables},
  "columns": ${rows},
  "installed_modules": ${modules_json},
  "generator": "scripts/odoo_schema_witness.sh"
}
JSON
# Publish the pair only once both are complete and agree, so a failure never
# leaves a new catalogue beside an old provenance (or a partial file).
# Each check is its own command: `a && b` does not stop under set -e when a fails.
[ "$rows" -gt 0 ] || { echo "the catalogue has no rows" >&2; exit 1; }
"$ODOO_PY" -c 'import json,sys; json.load(open(sys.argv[1]))' "$stage/provenance.json"
# Two renames cannot be one atomic step, so keep the previous pair until both
# new files are in place, and put it back if either rename fails.
for f in pg_columns.tsv pg_columns.provenance.json; do
  [ ! -e "${prefix}.$f" ] || cp -p "${prefix}.$f" "$stage/old.$f"
done
publish() {
  mv "$stage/columns.tsv" "${prefix}.pg_columns.tsv" &&
    mv "$stage/provenance.json" "${prefix}.pg_columns.provenance.json"
}
if ! publish; then
  # Try both paths whatever happens to the first; each step is checked on
  # its own, because under set -e a failing command would end the loop.
  failed=""
  for f in pg_columns.tsv pg_columns.provenance.json; do
    if [ -e "$stage/old.$f" ]; then
      cp -p "$stage/old.$f" "${prefix}.$f" || failed="$failed ${prefix}.$f"
    else
      rm -f "${prefix}.$f" || failed="$failed ${prefix}.$f"
    fi
  done
  if [ -n "$failed" ]; then
    # The EXIT trap removes $stage, so move the backups beside the outputs.
    keep="${prefix}.pg_columns.recovery.$$"
    mkdir -p "$keep" && cp -p "$stage"/old.* "$keep"/ 2>/dev/null || true
    echo "publishing failed and could not restore:${failed}; backups kept in $keep" >&2
    exit 1
  fi
  echo "publishing failed; the previous pair is restored" >&2
  exit 1
fi
echo "wrote ${prefix}.pg_columns.tsv (${rows} columns, ${tables} tables)"
