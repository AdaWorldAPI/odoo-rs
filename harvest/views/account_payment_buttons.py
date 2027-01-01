# The buttons of the form of account.payment, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 shows them. By scripts/oracle/export_buttons.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _payment_buttons(self, payment):
        has_groups = self.env.user.has_groups
        shown = []
        if not (payment.state != 'draft'):
            shown.append(('action_post', 'Confirm', {}, ''))
        if not (payment.state != 'in_process' or payment.move_id):
            shown.append(('action_validate', 'Validate', {}, ''))
        if not (payment.state != 'in_process' or not payment.is_sent):
            shown.append(('action_reject', 'Reject', {}, ''))
        if has_groups('account.group_account_invoice') and not (payment.state in 'draft'):
            shown.append(('action_draft', 'Reset to Draft', {}, ''))
        if has_groups('account.group_account_invoice') and not (('amount_available_for_refund' in payment._fields and payment.amount_available_for_refund) <= 0):
            shown.append(('action_refund_wizard', 'Refund', {}, ''))
        if has_groups('account.group_account_invoice') and not (payment.state != 'in_process' or not payment.move_id or (not payment.need_cancel_request)):
            shown.append(('button_request_cancel', 'Request Cancel', {}, ''))
        if not (payment.state != 'in_process' or payment.is_sent or payment.payment_method_code != 'manual'):
            shown.append(('mark_as_sent', 'Mark as Sent', {}, ''))
        if not (payment.state != 'in_process' or not payment.is_sent or payment.payment_method_code != 'manual'):
            shown.append(('unmark_as_sent', 'Unmark as Sent', {}, ''))
        if not (not payment.id or not (payment.state == 'draft' or (payment.state == 'in_process' and payment.is_sent))):
            shown.append(('action_cancel', 'Cancel', {}, ''))
        return shown
