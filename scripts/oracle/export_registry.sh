#!/usr/bin/env bash
# Writes harvest/registry from the registry of a database with `account`, and what
# `account_peppol`, `l10n_din5008`, `base_vat` and `l10n_be` add to it.
#
# usage: scripts/oracle/export_registry.sh     (see lib.sh)
source "$(dirname "$0")/lib.sh"
install_base account
export REGISTRY_OUT="$root/harvest/registry"
export REGISTRY_MODELS="mail.scheduled.message mail.message.schedule mail.guest mail.alias mail.mail mail.template res.bank mail.alias.domain mail.message mail.message.subtype mail.tracking.value mail.followers mail.notification mail.activity mail.activity.type ir.model.fields ir.model.fields.selection account.account account.account.tag account.analytic.account account.analytic.distribution.model account.analytic.line account.analytic.plan account.bank.statement account.bank.statement.line account.cash.rounding account.fiscal.position account.fiscal.position.account account.incoterms account.full.reconcile account.journal account.move account.move.line account.move.reversal account.partial.reconcile account.payment account.payment.method account.payment.method.line account.payment.register account.payment.term account.payment.term.line account.tax account.tax.group account.tax.repartition.line decimal.precision product.product product.supplierinfo product.template res.company res.currency res.currency.rate res.partner res.partner.bank res.partner.category res.users ir.attachment ir.config_parameter account.lock_exception res.groups account.analytic.applicability account.code.mapping account.group res.country res.lang uom.uom product.template.attribute.line product.template.attribute.value product.attribute product.attribute.value product.category res.country.group res.country.state ir.model.data ir.sequence ir.sequence.date_range payment.method payment.provider payment.token payment.transaction product.pricelist product.pricelist.item product.tag product.combo product.combo.item product.template.attribute.exclusion product.uom account.chart.template snailmail.letter ir.model ir.module.module ir.model.access ir.rule ir.cron ir.cron.progress ir.ui.view ir.embedded.actions ir.actions.actions ir.actions.act_window ir.actions.act_window.view ir.actions.act_window_close ir.actions.act_url ir.actions.report report.paperformat validate.account.move account.move.send account.move.send.wizard account.move.send.batch.wizard payment.link.wizard res.partner.industry properties.base.definition"
write() { # database
  odoo_shell "$1" "$here/export_registry.py" >"$work/export.log" 2>&1 || { tail -20 "$work/export.log" >&2; exit 1; }
}
write "${run}_base"
(cd "$REGISTRY_OUT" && rm -f ./*.diff && mkdir "$work/without" && cp ./*.tsv "$work/without")
# What an addon adds that Odoo installs with `account` in some countries only is
# written as what differs, for a database that has it.
difference() { # addon, models of its own
  local database="${run}_$1" with="$work/$1"
  clone "${run}_${on:-base}" "$database"
  odoo "$database" -i "$1" --stop-after-init >"$work/install.log" 2>&1 || { tail -20 "$work/install.log" >&2; exit 1; }
  mkdir "$with"
  REGISTRY_OUT="$with" REGISTRY_MODELS="$REGISTRY_MODELS $own ${*:2}" write "$database"
  for table in fields models constraints ondelete triggers; do
    (cd "$work" && diff -U0 --label "$table.tsv" --label "$table.tsv" "${on:-without}/$table.tsv" "$1/$table.tsv") || [ $? -eq 1 ]
  done >"$REGISTRY_OUT/$1${on:+.$on}.diff"
}
own="" on=""
peppol="account.peppol.response account_edi_proxy_client.user peppol.registration"
difference account_peppol $peppol
# `l10n_be` brings `base_vat` along, so what it adds has both. They change lines that
# `account_peppol` changes too, so there is another one of each for a database with that.
for on in "" account_peppol; do
  for addon in l10n_din5008 base_vat l10n_be; do
    own="${on:+$peppol}" difference "$addon"
    dropdb "${run}_$addon" && rm -r "${work:?}/$addon"
  done
done
wc -l "$REGISTRY_OUT"/*
