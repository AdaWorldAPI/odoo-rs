# The lists of lines in the form of account.move, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 shows them. By scripts/oracle/export_buttons.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _move_lines(self, move):
        has_groups = self.env.user.has_groups
        shown = []
        if not (move.move_type == 'entry'):
            columns = []
            if not (move.move_type in ('in_invoice', 'in_refund', 'in_receipt') or (move.move_type in ('out_invoice', 'out_refund', 'out_receipt') and (not move.is_sale_installed))):
                columns.append(('product_id', '', (), False))
            columns.append(('name', '', (), False))
            if has_groups('account.group_account_readonly'):
                columns.append(('account_id', '', (), False))
            if not (move.move_type in ('out_invoice', 'out_refund', 'out_receipt') and (not move.is_sale_installed)):
                columns.append(('quantity', '', (), False))
            if has_groups('uom.group_uom') and not (move.move_type in ('out_invoice', 'out_refund', 'out_receipt') and (not move.is_sale_installed)):
                columns.append(('product_uom_id', '', (), False))
            columns.append(('price_unit', 'Price', (), False))
            columns.append(('tax_ids', '', (), False))
            if has_groups('account.group_partial_purchase_deductibility') and not (move.move_type not in ('in_invoice', 'in_refund', 'in_receipt')):
                columns.append(('deductible_amount', 'Professional %', (), False))
            if not (move.move_type not in ['in_invoice', 'in_refund', 'in_receipt'] and move.company_price_include == 'tax_included'):
                columns.append(('price_subtotal', 'Amount', (), False))
            if not (move.move_type in ['in_invoice', 'in_refund', 'in_receipt'] or move.company_price_include == 'tax_excluded'):
                columns.append(('price_total', 'Amount', (), False))
            shown.append(('Invoice Lines', move.invoice_line_ids.sorted(lambda line: (line.sequence, line.id)), columns, ('price_subtotal', 'price_total'), not (move.move_type not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or move.payment_state == 'invoicing_legacy'), has_groups('account.group_account_invoice,account.group_account_readonly') and not (move.state != 'posted' or not move.invoice_has_outstanding)))
        if has_groups('account.group_account_readonly') and not (move.payment_state == 'invoicing_legacy' and move.move_type != 'entry'):
            columns = []
            columns.append(('account_id', '', ('line_section', 'line_note'), False))
            if not (move.move_type != 'entry'):
                columns.append(('partner_id', '', (), False))
            columns.append(('name', '', (), False))
            columns.append(('debit', '', ('line_section', 'line_subsection', 'line_note'), True))
            columns.append(('credit', '', ('line_section', 'line_subsection', 'line_note'), True))
            columns.append(('tax_tag_ids', 'Tax Grids', (), False))
            shown.append(('Journal Items', move.line_ids.sorted(lambda line: (line.sequence, line.id)), columns, (), False, False))
        return shown
