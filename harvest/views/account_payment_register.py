# When the window of account.payment.register shows what, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_windows.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _payment_window(self, wizard):
        return [
            bool(wizard.total_payments_amount == 1),
            bool(wizard.total_payments_amount != 1),
            bool(not wizard.hide_writeoff_section),
            bool(wizard.untrusted_payments_count == 0),
            bool(not wizard.missing_account_partners),
            bool(not wizard.duplicate_payment_ids),
            bool(not (wizard.actionable_errors or [])),
            bool(not wizard.use_electronic_payment_method or not wizard.can_edit_wizard or (wizard.can_group_payments and (not wizard.group_payment))),
            bool(not wizard.show_partner_bank_account or not wizard.can_edit_wizard or (wizard.can_group_payments and (not wizard.group_payment))),
            bool(wizard.payment_type == 'inbound'),
            bool(wizard.require_partner_bank_account and wizard.can_edit_wizard and (not wizard.can_group_payments or not wizard.group_payment)),
            bool(not wizard.can_group_payments),
            bool(not wizard.show_payment_difference),
            bool(not wizard.show_payment_difference or wizard.is_register_payment_on_draft),
            bool(not wizard.show_payment_difference or (wizard.hide_writeoff_section or wizard.payment_difference_handling == 'open')),
            bool(wizard.payment_difference_handling == 'reconcile' and (not wizard.early_payment_discount_mode)),
            bool(not wizard.show_payment_difference or (wizard.hide_writeoff_section or wizard.payment_difference_handling == 'open') or wizard.writeoff_is_exchange_account),
            bool(wizard.payment_difference_handling == 'reconcile'),
            bool(not wizard.can_edit_wizard or (wizard.can_group_payments and (not wizard.group_payment))),
            bool(not wizard.installments_switch_html),
            bool(not wizard.qr_code),
        ]
