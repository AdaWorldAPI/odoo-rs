#!/usr/bin/env bash
# Writes harvest/registry from the registry of a database with `account`.
#
# usage: scripts/oracle/export_registry.sh     (see lib.sh)
source "$(dirname "$0")/lib.sh"
install_base account
export REGISTRY_OUT="$root/harvest/registry"
export REGISTRY_MODELS="account.move account.move.line account.tax account.tax.group account.tax.repartition.line account.journal account.payment.term account.payment.term.line account.cash.rounding res.company res.currency res.currency.rate account.fiscal.position account.account res.partner product.product product.supplierinfo account.account.tag decimal.precision product.template res.partner.bank account.analytic.account account.analytic.plan account.analytic.line account.analytic.distribution.model res.partner.category res.users account.bank.statement account.bank.statement.line account.payment.method.line account.payment account.partial.reconcile account.full.reconcile"
odoo_shell "${run}_base" "$here/export_registry.py" >"$work/export.log" 2>&1 || { tail -20 "$work/export.log" >&2; exit 1; }
wc -l "$REGISTRY_OUT"/*.tsv
