# What the client evaluates in the form of account.payment, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_form.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _form_of_payment(self, payment, context):
        return [
            bool(not payment['duplicate_payment_ids'] or payment['state'] != 'draft'),
            bool(payment['reconciled_invoices_count'] == 0),
            bool(payment['reconciled_bills_count'] == 0),
            bool(payment['reconciled_statement_lines_count'] == 0),
            bool(payment.get('refunds_count') == 0),
            bool(payment['state'] == 'draft'),
            bool(payment['state'] != 'draft'),
            bool(payment['state'] != 'draft' and payment['state'] != 'draft'),
            bool(payment['partner_type'] != 'customer' and payment['partner_type'] != 'supplier'),
            bool(not payment.get('use_electronic_payment_method')),
            bool(((not payment['show_partner_bank_account'] or payment['partner_type'] != 'customer' or payment['payment_type'] == 'inbound') and (not payment['show_partner_bank_account'] or payment['partner_type'] != 'supplier' or payment['payment_type'] == 'inbound')) and (not payment['show_partner_bank_account'] or payment['payment_type'] == 'outbound')),
            bool((payment['require_partner_bank_account'] and payment['require_partner_bank_account']) and payment['require_partner_bank_account']),
            bool(not payment.get('source_payment_id')),
            bool(not payment['qr_code']),
            bool(payment['partner_type'] != 'customer'),
            bool(payment['partner_type'] != 'supplier'),
            bool(not payment['show_partner_bank_account'] or payment['partner_type'] != 'customer' or payment['payment_type'] == 'inbound'),
            bool(payment['require_partner_bank_account']),
            bool(not payment['show_partner_bank_account'] or payment['partner_type'] != 'supplier' or payment['payment_type'] == 'inbound'),
            bool(not payment['show_partner_bank_account'] or payment['payment_type'] == 'outbound'),
        ]

    def _form_domain_of_payment(self, number, line, payment, context):
        if number == 0:
            return (payment['company_id'] and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [payment['company_id']])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + ['|', ('parent_id', '=', False), ('is_company', '=', True)]
        if number == 1:
            return []
        if number == 2:
            return [('id', 'in', payment['available_journal_ids'])]
        if number == 3:
            return [('id', 'in', payment['available_payment_method_line_ids'])]
        if number == 4:
            return [('id', 'in', payment.get('suitable_payment_token_ids'))]
        if number == 5:
            return (payment['company_id'] and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [payment['company_id']])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + [('id', 'in', payment['available_partner_bank_ids'])]
        return []

    def _form_context_of_payment(self, of, name, line, payment, context):
        if of == 'payment' and name == 'partner_id':
            return {'default_is_company': True}
        if of == 'payment' and name == 'payment_method_line_id':
            return {'hide_payment_journal_id': 1}
        if of == 'payment' and name == 'partner_bank_id':
            return {'default_partner_id': payment['partner_id'], 'display_account_trust': True}
        return {}
