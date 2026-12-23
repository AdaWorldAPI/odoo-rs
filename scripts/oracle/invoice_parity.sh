#!/usr/bin/env bash
# Creates and edits random invoices in a live Odoo and in od-invoice, and
# compares every journal item and total after each step.
#
# usage: scripts/oracle/invoice_parity.sh [cases] [seed]     (see lib.sh)
# RECORD=1 writes the recording to the committed fixture instead.
source "$(dirname "$0")/lib.sh"
install_base account
export ORACLE="$here" INVOICE_CASES="${1:-400}" INVOICE_SEED="${2:-$RANDOM}" INVOICE_OUT="$work/invoices.ndjson"
echo "seed $INVOICE_SEED"
odoo_shell "${run}_base" "$here/record_invoices.py" >"$work/record.log" 2>&1 || { tail -20 "$work/record.log" >&2; exit 1; }
grep "^RECORDED $INVOICE_CASES" "$work/record.log" || { tail -20 "$work/record.log" >&2; exit 1; }
if [ -n "${RECORD:-}" ]; then
  gzip -9nc "$INVOICE_OUT" >"$root/crates/od-invoice/tests/fixtures/invoices.observed.ndjson.gz"
else
  (cd "$root" && INVOICE_OBSERVED="$INVOICE_OUT" cargo test -q -p od-invoice --test invoice_parity)
fi
