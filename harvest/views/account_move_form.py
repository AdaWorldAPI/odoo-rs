# What the client evaluates in the form of account.move, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_form.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _form_of_move(self, move, context):
        return [
            bool(not move['alerts']),
            bool(not move['is_exact_move_duplicate'] and (not move['duplicated_ref_ids'] or move['is_exact_move_duplicate'] or move['state'] != 'draft')),
            bool(not move.get('payment_count')),
            bool(not move['adjusting_entries_move_ids']),
            bool(move['adjusting_entry_origin_moves_count'] != 1 or not move['adjusting_entry_origin_move_ids']),
            bool(not move['adjusting_entry_origin_move_ids'] or move['adjusting_entry_origin_moves_count'] == 1),
            bool(move.get('transaction_count') == 0),
            bool(move['move_type'] == 'entry' and move['move_type'] != 'entry'),
            bool(not move['show_journal']),
            bool(move['state'] != 'draft'),
            bool(move['move_type'] == 'entry'),
            bool(move['state'] in ['cancel', 'posted'] and move['state'] != 'draft'),
            bool(move['move_type'] == 'entry' and (move['currency_id'] == move['company_currency_id'] or move['move_type'] == 'entry')),
            bool(move['currency_id'] == move['company_currency_id'] or move['move_type'] == 'entry'),
            bool(not move['show_name_warning']),
            bool(not (move['name'] or move['name_placeholder'] or move['quick_edit_mode'])),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'out_receipt', 'in_invoice', 'in_refund', 'in_receipt') or move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt')),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'out_receipt')),
            bool(move['move_type'] == 'entry' or not move['quick_edit_mode']),
            bool((move['move_type'] not in ('in_invoice', 'in_receipt', 'in_refund') and move['move_type'] != 'entry') and (move['move_type'] not in ('out_invoice', 'out_refund') or move['move_type'] == 'entry')),
            bool(not move['tax_cash_basis_origin_move_id']),
            bool(move['state'] != 'draft' or move['move_type'] not in ('in_invoice', 'in_refund')),
            bool(move['state'] != 'draft' and move['state'] != 'draft'),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'out_receipt') and move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt')),
            bool(move['move_type'] in ('out_invoice', 'out_refund', 'out_receipt') and (not move['quick_edit_mode']) and (not (move['state'] == 'posted' and move['date'] != move['invoice_date']))),
            bool(move['inalterable_hash'] != False and move['inalterable_hash']),
            bool(move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt') and (move['move_type'] not in ('out_invoice', 'out_refund') or (move['move_type'] == 'entry' or move['move_type'] not in ('out_invoice', 'out_refund')))),
            bool(((move['is_move_sent'] and move['state'] != 'draft') and (move['is_move_sent'] and move['state'] != 'draft')) and (move['is_move_sent'] and move['state'] != 'draft')),
            bool((move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt') and (move['move_type'] not in ('out_invoice', 'out_refund') or (move['move_type'] == 'entry' or move['move_type'] != 'out_invoice'))) and (move['move_type'] not in ('out_invoice', 'out_refund') or (move['move_type'] == 'entry' or move['move_type'] != 'out_refund'))),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or move['invoice_payment_term_id']),
            bool(move['state'] in ['cancel', 'posted']),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt')),
            bool(not move['show_taxable_supply_date']),
            bool(not move['show_delivery_date'] and (move['move_type'] not in ('out_invoice', 'out_refund') or move['move_type'] == 'entry')),
            bool(move['state'] != 'draft' or (move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt') and (not move['quick_edit_mode']))),
            bool((move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or move['payment_state'] == 'invoicing_legacy') or move['move_type'] == 'entry'),
            bool((move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or move['payment_state'] == 'invoicing_legacy') or (move['move_type'] == 'entry' or not move['invoice_payments_widget'])),
            bool((move['state'] != 'posted' or not move['invoice_has_outstanding']) or move['move_type'] == 'entry'),
            bool(move['payment_state'] == 'invoicing_legacy' and move['move_type'] != 'entry'),
            bool(move['move_type'] not in ('out_invoice', 'out_refund') or move['move_type'] == 'entry'),
            bool(move['move_type'] not in ('out_invoice', 'out_refund') or (move['move_type'] == 'entry' or not move['display_qr_code'])),
            bool(move['move_type'] == 'entry' or move['move_type'] in ('out_receipt', 'in_receipt')),
            bool(move['state'] in ['cancel', 'posted'] and move['state'] in ['cancel', 'posted']),
            bool((move['move_type'] == 'entry' or move['move_type'] in ('in_invoice', 'in_refund', 'in_receipt')) and (move['move_type'] == 'entry' or move['move_type'] in ('out_invoice', 'out_refund', 'out_receipt'))),
            bool(move['move_type'] == 'entry' or (move['move_type'] not in ('in_invoice', 'in_refund') or not move['invoice_source_email'])),
            bool((move['move_type'] == 'entry' or move['move_type'] in ('out_receipt', 'in_receipt')) and (move['move_type'] != 'entry' or move['move_type'] != 'entry')),
            bool((move['move_type'] == 'entry' or move['auto_post'] in ('no', 'at_date')) and (move['move_type'] != 'entry' or move['auto_post'] in ('no', 'at_date'))),
            bool(move['move_type'] != 'entry' or (move['move_type'] != 'entry' or not move['reversed_entry_id'])),
            bool(move['name'] or move['name_placeholder'] or move['quick_edit_mode']),
            bool(move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt')),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'out_receipt', 'in_invoice', 'in_refund', 'in_receipt')),
            bool(move['move_type'] not in ('in_invoice', 'in_receipt', 'in_refund')),
            bool(move['move_type'] != 'entry'),
            bool(move['move_type'] in ('in_invoice', 'in_refund', 'in_receipt')),
            bool(move['inalterable_hash'] != False),
            bool(move['is_move_sent'] and move['state'] != 'draft'),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or not move['invoice_payment_term_id']),
            bool(move['move_type'] not in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') or (move['state'] != 'draft' or move['invoice_payment_term_id'])),
            bool(not move['show_delivery_date']),
            bool(move['show_journal']),
            bool(move['posted_before'] and move['name'] not in (False, '', '/')),
            bool(move['move_type'] == 'entry' or not move['show_journal']),
            bool((move['move_type'] == 'entry' or not move['show_journal']) or (move['state'] != 'draft' or move.get('invoice_currency_rate') == move['expected_currency_rate'])),
            bool(move['move_type'] == 'entry' or move['currency_id'] == move['company_currency_id']),
            bool(move['move_type'] == 'entry' or move['currency_id'] == move['company_currency_id'] or (move['show_journal'] or move['state'] != 'draft' or move.get('invoice_currency_rate') == move['expected_currency_rate'])),
            bool(move['move_type'] == 'entry' or move['move_type'] not in ('out_invoice', 'out_refund')),
            bool(move['move_type'] == 'entry' or move['move_type'] not in ('out_invoice', 'out_refund') or move['move_type'] != 'out_invoice'),
            bool(move['move_type'] == 'entry' or move['move_type'] not in ('out_invoice', 'out_refund') or move['move_type'] != 'out_refund'),
            bool(move['inalterable_hash']),
            bool(move['move_type'] == 'entry' or move['move_type'] not in ('out_invoice', 'out_refund') or (not move['display_qr_code'])),
            bool(move['move_type'] == 'entry' or move['move_type'] in ('in_invoice', 'in_refund', 'in_receipt')),
            bool(move['move_type'] == 'entry' or move['move_type'] in ('out_invoice', 'out_refund', 'out_receipt')),
            bool(move['move_type'] == 'entry' or move['auto_post'] in ('no', 'at_date')),
            bool(move['move_type'] == 'entry' or not move.get('peppol_message_uuid')),
            bool(move['move_type'] != 'entry' or move['auto_post'] in ('no', 'at_date')),
        ]

    def _form_of_line(self, line, move, context):
        return [
            bool(line['display_type'] not in ('line_section', 'line_subsection', 'line_note')),
            bool(move['move_type'] not in ('in_invoice', 'in_refund', 'in_receipt')),
            bool(move['move_type'] not in ['in_invoice', 'in_refund', 'in_receipt'] and move['company_price_include'] == 'tax_included'),
            bool(move['move_type'] in ['in_invoice', 'in_refund', 'in_receipt'] or move['company_price_include'] == 'tax_excluded'),
        ]

    def _form_of_item(self, line, move, context):
        return [
            bool(line['display_type'] in ('line_section', 'line_note')),
            bool(line['display_type'] not in ('line_section', 'line_note')),
            bool(move['move_type'] != 'entry'),
            bool(line['display_type'] in ('line_section', 'line_note') or context.get('view_no_maturity')),
            bool(line['display_type'] in ('line_section', 'line_note') or line['tax_line_id'] or (move['move_type'] in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') and line['account_type'] in ('asset_receivable', 'liability_payable'))),
            bool(move['move_type'] in ('out_invoice', 'out_refund', 'in_invoice', 'in_refund', 'out_receipt', 'in_receipt') and line['display_type'] in ('line_section', 'line_note', 'product')),
            bool(line['display_type'] in ('line_section', 'line_subsection', 'line_note')),
            bool(context.get('view_no_maturity')),
        ]

    def _form_domain(self, number, line, move, context):
        if number == 0:
            return (move['company_id'] and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [move['company_id']])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + []
        if number == 1:
            return []
        if number == 2:
            return [('company_id', '=', move['company_id']), ('partner_id', 'child_of', [move['partner_id']]), ('move_type', '=', move['move_type'])]
        if number == 3:
            return [('partner_id', '=', move['bank_partner_id'])]
        if number == 4:
            return (move['company_id'] and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [move['company_id']])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + [('id', 'in', move['suitable_journal_ids'])]
        if number == 5:
            return [('share', '=', False)]
        if number == 6:
            return [('partner_id.ref_company_ids', 'parent_of', move['company_id'])]
        if number == 7:
            return [('payment_type', '=', 'inbound'), ('company_id', 'parent_of', move['company_id'])]
        if number == 8:
            return [('payment_type', '=', 'outbound'), ('company_id', 'parent_of', move['company_id'])]
        if number == 9:
            return (move['company_id'] and [('company_id', 'in', [move['company_id']] + [False])] or [('company_id', '=', False)]) + []
        if number == 10:
            return context.get('default_move_type') in ('out_invoice', 'out_refund', 'out_receipt') and [('sale_ok', '=', True)] or [('purchase_ok', '=', True)]
        if number == 11:
            return [('company_ids', 'parent_of', line['company_id']), ('account_type', 'not in', ('asset_receivable', 'liability_payable', 'off_balance'))]
        if number == 12:
            return [('id', 'in', line['allowed_uom_ids'])]
        if number == 13:
            return [('type_tax_use', '=?', move['invoice_filter_type_domain']), ('company_id', 'parent_of', move['company_id']), ('country_id', '=', move['tax_country_id'])]
        if number == 14:
            return [('company_ids', 'parent_of', line['company_id'])]
        if number == 15:
            return ['|', ('parent_id', '=', False), ('is_company', '=', True)]
        if number == 16:
            return []
        if number == 17:
            return [('type_tax_use', '=?', move['invoice_filter_type_domain']), ('company_id', 'parent_of', move['company_id'])]
        return []

    def _form_context(self, of, name, line, move, context):
        if of == 'move' and name == 'duplicated_ref_ids':
            return {'name_as_amount_total': True}
        if of == 'move' and name == 'partner_id':
            return {'res_partner_search_mode': context.get('default_move_type', 'entry') in ('out_invoice', 'out_refund', 'out_receipt') and 'customer' or (context.get('default_move_type', 'entry') in ('in_invoice', 'in_refund', 'in_receipt') and 'supplier') or False, 'show_address': 1, 'default_is_company': True, 'show_vat': True}
        if of == 'move' and name == 'invoice_vendor_bill_id':
            return {'show_total_amount': True}
        if of == 'move' and name == 'partner_bank_id':
            return {'default_partner_id': move['bank_partner_id'], 'display_account_trust': True}
        if of == 'move' and name == 'invoice_payment_term_id':
            return {'example_date': move['invoice_date'], 'example_amount': move['tax_totals']['total_amount_currency']}
        if of == 'move' and name == 'invoice_line_ids':
            return {'default_move_type': context.get('default_move_type'), 'journal_id': move['journal_id'], 'default_partner_id': move['commercial_partner_id'], 'default_currency_id': move['currency_id'] or move['company_currency_id'], 'default_display_type': 'product', 'quick_encoding_vals': move['quick_encoding_vals']}
        if of == 'move' and name == 'line_ids':
            return {'default_move_type': context.get('default_move_type'), 'line_ids': move.get('line_ids'), 'journal_id': move['journal_id'], 'default_partner_id': move['commercial_partner_id'], 'default_currency_id': move['currency_id'] or move['company_currency_id'], 'kanban_view_ref': 'account.account_move_line_view_kanban_mobile'}
        if of == 'invoice_line_ids' and name == 'account_id':
            return {'partner_id': line['partner_id'], 'move_type': move['move_type'], 'search_default_type_asset_fixed': 'in_' in move['move_type'], 'search_default_type_expense': 'in_' in move['move_type'], 'search_default_type_expense_direct_cost': 'in_' in move['move_type'], 'search_default_account_type': 'out_' in move['move_type'] and 'income', 'preferred_account_type': 'out_' in move['move_type'] and 'income' or ('in_' in move['move_type'] and 'expense')}
        if of == 'invoice_line_ids' and name == 'tax_ids':
            return {'append_fields': not move['invoice_filter_type_domain'] and ['type_tax_use'], 'active_test': True, 'dynamic_fiscal_position_id': move['fiscal_position_id']}
        if of == 'line_ids' and name == 'tax_ids':
            return {'append_fields': not move['invoice_filter_type_domain'] and ['type_tax_use'], 'active_test': True}
        return {}
