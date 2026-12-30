# The buttons of the form of account.move, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 shows them. By scripts/oracle/export_buttons.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _move_buttons(self, move):
        has_groups = self.env.user.has_groups
        shown = []
        if has_groups('account.group_account_invoice') and not (move.hide_post_button or move.move_type != 'entry'):
            shown.append(('action_post', 'Post', {'validate_analytic': True, 'disable_abnormal_invoice_detection': False}, ''))
        if has_groups('account.group_account_invoice') and not (move.hide_post_button or move.move_type == 'entry' or move.display_inactive_currency_warning):
            shown.append(('action_post', 'Confirm', {'validate_analytic': True, 'disable_abnormal_invoice_detection': False}, ''))
        if not (not move.display_send_button or not move.highlight_send_button):
            shown.append(('action_invoice_sent', 'Send', {}, ''))
        if not (not move.display_send_button or move.highlight_send_button):
            shown.append(('action_invoice_sent', 'Send', {}, ''))
        if not (move.state != 'posted' or move.is_being_sent or move.invoice_pdf_report_id or (move.move_type in ('entry', 'in_invoice', 'in_refund', 'in_receipt'))):
            shown.append(('action_print_pdf', 'Print', {}, ''))
        if not (move.state != 'posted' or (not move.is_being_sent and (not move.invoice_pdf_report_id)) or move.move_type in ('in_invoice', 'in_refund', 'in_receipt')):
            shown.append(('action_print_pdf', 'Print', {}, ''))
        if has_groups('account.group_account_invoice') and not ((move.state != 'posted' or move.payment_state not in ('not_paid', 'partial', 'in_payment') or move.move_type not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or move.invoice_has_outstanding) or ('authorized_transaction_ids' in move._fields and move.authorized_transaction_ids)):
            shown.append(('action_register_payment', 'Pay', {'dont_redirect_to_payments': True, 'display_account_trust': True}, ''))
        if has_groups('account.group_account_invoice') and not (move.move_type not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund') or move.state != 'posted' or (not ('authorized_transaction_ids' in move._fields and move.authorized_transaction_ids))):
            shown.append(('payment_action_capture', 'Capture Transaction', {}, ''))
        if has_groups('account.group_account_invoice') and not (move.move_type not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund') or move.state != 'posted' or (not ('authorized_transaction_ids' in move._fields and move.authorized_transaction_ids))):
            shown.append(('payment_action_void', 'Void Transaction', {}, "Are you sure you want to void the authorized transaction? This action can't be undone."))
        if has_groups('account.group_account_invoice') and not ((move.state != 'posted' or move.payment_state not in ('not_paid', 'partial', 'in_payment') or move.move_type not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or (not move.invoice_has_outstanding)) or ('authorized_transaction_ids' in move._fields and move.authorized_transaction_ids)):
            shown.append(('action_register_payment', 'Pay', {'dont_redirect_to_payments': True, 'display_account_trust': True}, ''))
        if not (move.move_type not in ('out_invoice', 'out_refund') or move.state in ('draft', 'cancel')):
            shown.append(('preview_invoice', 'Preview', {}, ''))
        if has_groups('account.group_account_invoice') and not (move.move_type not in ('out_invoice', 'in_invoice') or move.state != 'posted'):
            shown.append(('action_reverse', 'Credit Note', {}, ''))
        if has_groups('account.group_account_invoice') and not (not move.id or move.state != 'draft' or move.move_type != 'entry'):
            shown.append(('button_cancel', 'Cancel Entry', {}, ''))
        if has_groups('account.group_account_invoice') and not (not move.id or move.state != 'draft' or move.move_type == 'entry'):
            shown.append(('button_cancel', 'Cancel', {}, ''))
        if has_groups('account.group_account_invoice') and not (not move.show_reset_to_draft_button):
            shown.append(('button_draft', 'Reset to Draft', {}, ''))
        if has_groups('account.group_account_invoice') and not (not move.restrict_mode_hash_table or move.inalterable_hash or move.state != 'posted'):
            shown.append(('button_hash', 'Lock', {}, ''))
        if has_groups('account.group_account_invoice') and not (move.state != 'posted' or move.show_reset_to_draft_button or (not move.need_cancel_request)):
            shown.append(('button_request_cancel', 'Request Cancel', {}, ''))
        if has_groups('account.group_account_user') and not (move.state != 'posted' or move.checked):
            shown.append(('button_set_checked', 'Reviewed', {}, ''))
        if not (('peppol_move_state' in move._fields and move.peppol_move_state) != 'to_send' or move.state == 'draft'):
            shown.append(('action_cancel_peppol_documents', 'Cancel PEPPOL', {}, ''))
        return shown
