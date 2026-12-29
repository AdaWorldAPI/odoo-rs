# Shared by the oracle drivers. Needs:
#   ODOO_SRC  a checkout of odoo/odoo at 9cd6f090 (nothing is written to it)
#   ODOO_PY   a Python with Odoo's requirements
#   PGHOST PGPORT PGUSER  a PostgreSQL role that may create databases
set -euo pipefail
: "${ODOO_SRC:?}" "${ODOO_PY:?}" "${PGHOST:?}" "${PGPORT:?}" "${PGUSER:?}"
export PGHOST PGPORT PGUSER PYTHONDONTWRITEBYTECODE=1
# Odoo goes through sets of texts in places that show in what it writes, the
# tracked fields of a record among them, and Python orders those by a hash
# that it draws anew for each process. With the hash fixed a run can be
# repeated, and it is the order that the Rust side reproduces.
export PYTHONHASHSEED=0
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
work="$(mktemp -d)"
# No bytecode from an earlier run: every module is compiled in this process.
export PYTHONPYCACHEPREFIX="$work/pyc"
run="odposting_$$"
odoo() { # database, further arguments
  local db="$1"; shift
  (cd "$ODOO_SRC" && "$ODOO_PY" ./odoo-bin "$@" --addons-path=addons,odoo/addons -d "$db" \
    --db_host "$PGHOST" --db_port "$PGPORT" --db_user "$PGUSER" --log-level=error)
}
# Nobody is asked but this machine: with account_peppol Odoo looks a partner up
# on its own server. `od-edit --offline` answers the same.
offline() {
  local nowhere=http://127.0.0.1:9
  env -u NO_PROXY -u no_proxy HTTP_PROXY=$nowhere HTTPS_PROXY=$nowhere http_proxy=$nowhere https_proxy=$nowhere "$@"
}
odoo_shell() { # database, script, further arguments; its log goes to stdout
  (cd "$ODOO_SRC" && offline "$ODOO_PY" ./odoo-bin shell --addons-path=addons,odoo/addons -d "$1" \
    --db_host "$PGHOST" --db_port "$PGPORT" --db_user "$PGUSER" --no-http --log-level=error "${@:3}" <"$2")
}
clone() { createdb -T "$1" "$2"; }
cleanup() {
  local status=$?
  # A script that starts background jobs uses `set -m`, so each has a group.
  for job in $(jobs -p); do kill -- "-$job" 2>/dev/null || true; done
  wait
  for db in $(psql -d postgres -XAtc "select datname from pg_database where datname like '${run}\_%'"); do
    # A vacuum may still be at work in it, which only a superuser can stop.
    for _ in 1 2 3 4 5; do dropdb --if-exists --force "$db" 2>/dev/null && continue 2; sleep 1; done
    echo "the database $db was left behind" >&2; status=1
  done
  rm -rf "$work"
  exit "$status"
}
trap cleanup EXIT
install_base() { # module
  createdb "${run}_base"
  odoo "${run}_base" -i "$1" --without-demo=True --stop-after-init >"$work/install.log" 2>&1 ||
    { tail -20 "$work/install.log" >&2; exit 1; }
}
build_editor() {
  (cd "$root" && cargo build -q -p od-invoice)
  editor="${CARGO_TARGET_DIR:-$root/target}/debug/od-edit"
  minor="$("$ODOO_PY" -c 'import sys; print(sys.version_info[1])')"
}
# What od-edit makes of the actions in a file; it exits with 1 when any is not
# done, which some must not be. `acts` is the id of the user, who is the
# superuser if it is not set.
edit() { # database, actions, further arguments
  "$editor" "${@:3}" "$(connection "$1")" "${acts:-1}" "$minor" "$2" || [ $? -eq 1 ]
}
connection() { echo "host=$PGHOST port=$PGPORT user=$PGUSER dbname=$1"; }
