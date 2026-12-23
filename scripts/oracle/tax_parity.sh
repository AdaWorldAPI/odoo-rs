#!/usr/bin/env bash
# Runs random documents through a live Odoo's tax engine and through the Rust
# generated from it, and compares every structure (crates/od-generated).
#
# usage: scripts/oracle/tax_parity.sh [cases] [seed]     (see lib.sh)
# RECORD=1 writes the recording to the committed fixture instead.
source "$(dirname "$0")/lib.sh"
install_base account
export ORACLE="$here"
export TAX_CASES="${1:-1500}" TAX_SEED="${2:-$RANDOM}" TAX_OUT="$work/tax.ndjson"
echo "seed $TAX_SEED"
odoo_shell "${run}_base" "$here/record_tax.py" >"$work/record.log" 2>&1 || { tail -20 "$work/record.log" >&2; exit 1; }
grep -q "^RECORDED $TAX_CASES" "$work/record.log" || { tail -20 "$work/record.log" >&2; exit 1; }
if [ -n "${RECORD:-}" ]; then
  gzip -9nc "$TAX_OUT" >"$root/crates/od-generated/tests/fixtures/tax.observed.ndjson.gz"
else
  (cd "$root" && TAX_OBSERVED="$TAX_OUT" cargo test -q -p od-generated --test tax_parity)
fi
