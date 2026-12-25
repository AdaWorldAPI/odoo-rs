#!/usr/bin/env bash
# Writes harvest/registry from the registry of a database with `account`.
#
# usage: scripts/oracle/export_registry.sh     (see lib.sh)
source "$(dirname "$0")/lib.sh"
install_base account
export REGISTRY_OUT="$root/harvest/registry"
export REGISTRY_MODELS="mail.scheduled.message mail.message.schedule mail.guest mail.alias mail.mail mail.template res.bank mail.alias.domain mail.message mail.message.subtype mail.tracking.value mail.followers mail.notification mail.activity ir.model.fields account.account account.account.tag account.analytic.account account.analytic.distribution.model account.analytic.line account.analytic.plan account.bank.statement account.bank.statement.line account.cash.rounding account.fiscal.position account.fiscal.position.account account.full.reconcile account.journal account.move account.move.line account.move.reversal account.partial.reconcile account.payment account.payment.method account.payment.method.line account.payment.register account.payment.term account.payment.term.line account.tax account.tax.group account.tax.repartition.line decimal.precision product.product product.supplierinfo product.template res.company res.currency res.currency.rate res.partner res.partner.bank res.partner.category res.users ir.attachment ir.config_parameter account.lock_exception res.groups account.analytic.applicability account.code.mapping account.group res.country res.lang uom.uom product.template.attribute.line product.template.attribute.value product.attribute product.attribute.value product.category res.country.group res.country.state ir.model.data ir.sequence ir.sequence.date_range payment.provider payment.token account.chart.template snailmail.letter ir.model ir.model.access ir.rule"
odoo_shell "${run}_base" "$here/export_registry.py" >"$work/export.log" 2>&1 || { tail -20 "$work/export.log" >&2; exit 1; }
wc -l "$REGISTRY_OUT"/*.tsv
