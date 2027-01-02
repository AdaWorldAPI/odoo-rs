# What the client evaluates in the form of res.partner, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_form.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _form_of_partner(self, partner, context):
        return [
            bool((((not partner.get('same_vat_partner_id') or partner.get('same_company_registry_partner_id')) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id')))) and (not (partner.get('same_vat_partner_id') and partner.get('same_company_registry_partner_id') and (partner.get('same_vat_partner_id') == partner.get('same_company_registry_partner_id'))) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id'))))) and (not (partner.get('same_vat_partner_id') and partner.get('same_company_registry_partner_id') and (partner.get('same_vat_partner_id') != partner.get('same_company_registry_partner_id'))) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id'))))),
            bool(((partner.get('same_vat_partner_id') or not partner.get('same_company_registry_partner_id')) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id')))) and (not (partner.get('same_vat_partner_id') and partner.get('same_company_registry_partner_id') and (partner.get('same_vat_partner_id') != partner.get('same_company_registry_partner_id'))) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id'))))),
            bool((((partner.get('same_vat_partner_id') or not partner.get('same_company_registry_partner_id')) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id')))) and (not (partner.get('same_vat_partner_id') and partner.get('same_company_registry_partner_id') and (partner.get('same_vat_partner_id') == partner.get('same_company_registry_partner_id'))) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id'))))) and (not (partner.get('same_vat_partner_id') and partner.get('same_company_registry_partner_id') and (partner.get('same_vat_partner_id') != partner.get('same_company_registry_partner_id'))) or (not partner.get('same_vat_partner_id') and (not partner.get('same_company_registry_partner_id'))))),
            bool(not partner.get('duplicate_bank_partner_ids')),
            bool(partner.get('supplier_invoice_count') == 0),
            bool(partner.get('payment_token_count') == 0),
            bool(not partner.get('is_company') and partner.get('is_company')),
            bool(partner.get('type') == 'contact' and partner.get('type') == 'contact'),
            bool(partner.get('user_ids')),
            bool((partner.get('is_company') and (not partner.get('parent_id')) or partner.get('company_name')) and partner.get('company_name') != ''),
            bool(not partner.get('company_name') or partner.get('company_name') == '' or partner.get('is_company')),
            bool(partner.get('is_company')),
            bool(not partner.get('perform_vies_validation')),
            bool(partner.get('active_lang_count') <= 1),
            bool(partner.get('parent_id') or not partner.get('is_company')),
            bool(not partner.get('is_company')),
            bool(partner.get('type') != 'delivery'),
            bool(not partner.get('is_company') and partner.get('parent_id')),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner['display_invoice_template_pdf_report_id']),
            bool((not partner.get('peppol_response_support') or (not partner.get('peppol_endpoint') or (not partner.get('is_company') and partner.get('parent_id')))) and (partner.get('peppol_response_support') or (not partner.get('peppol_endpoint') or (not partner.get('is_company') and partner.get('parent_id'))))),
            bool(not partner['show_credit_limit'] or (not partner.get('is_company') and partner.get('parent_id'))),
            bool(not partner['show_credit_limit'] or (not partner.get('is_company') and partner.get('parent_id') or not partner.get('use_partner_credit_limit'))),
            bool(partner.get('type') == 'contact'),
            bool(partner.get('parent_id')),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner['display_invoice_edi_format']),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner.get('peppol_endpoint')),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner.get('peppol_endpoint') or (not partner.get('peppol_response_support'))),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner.get('peppol_endpoint') or partner.get('peppol_response_support')),
            bool(not partner.get('is_company') and partner.get('parent_id') or (partner.get('peppol_verification_state') != 'valid' or partner.get('country_code'))),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner['show_credit_limit']),
            bool(not partner.get('is_company') and partner.get('parent_id') or not partner['show_credit_limit'] or (not partner.get('use_partner_credit_limit'))),
            bool(partner.get('is_company') or not partner.get('parent_id')),
        ]

    def _form_of_address(self, line, partner, context):
        return [
            bool(line.get('type') == 'contact'),
            bool(line.get('user_ids')),
            bool(line.get('is_company') or line.get('type') != 'contact'),
            bool(line.get('type') != 'delivery'),
            bool(not line['name']),
            bool(line['name']),
            bool(not line.get('email')),
            bool(not line.get('phone')),
            bool(not line.get('function') or line.get('is_company')),
            bool(not (line.get('type') != 'contact' and (line.get('city') or line.get('country_id')))),
        ]

    def _form_domain_of_partner(self, number, line, partner, context):
        if number == 0:
            return [('is_company', '=', True)]
        if number == 1:
            return [('country_id', '=?', partner.get('country_id'))]
        if number == 2:
            return []
        if number == 3:
            return [('share', '=', False)]
        if number == 4:
            return ['|', ('company_id', '=', False), ('company_id', 'parent_of', [context.get('allowed_company_ids')[0]])] + []
        if number == 5:
            return ['|', ('company_id', '=', False), ('company_id', 'parent_of', [context.get('allowed_company_ids')[0]])] + [('journal_id.active', '=', True), ('payment_type', '=', 'inbound'), ('company_id', 'parent_of', context.get('allowed_company_ids')[0])]
        if number == 6:
            return [('company_id', 'in', (context.get('allowed_company_ids')[0], False))]
        if number == 7:
            return ['|', ('company_id', '=', False), ('company_id', 'parent_of', [context.get('allowed_company_ids')[0]])] + [('journal_id.active', '=', True), ('payment_type', '=', 'outbound'), ('company_id', 'parent_of', context.get('allowed_company_ids')[0])]
        if number == 8:
            return [('company_ids', 'parent_of', [context.get('allowed_company_ids')[0]])] + [('account_type', '=', 'asset_receivable')]
        if number == 9:
            return [('company_ids', 'parent_of', [context.get('allowed_company_ids')[0]])] + [('account_type', '=', 'liability_payable')]
        if number == 10:
            return [('id', 'in', partner['available_invoice_template_pdf_report_ids'])]
        if number == 11:
            return []
        if number == 12:
            return [('country_id', '=?', line.get('country_id'))]
        return []

    def _form_context_of_partner(self, of, name, line, partner, context):
        if of == 'partner' and name == 'same_vat_partner_id':
            return {'show_address': False, 'show_vat': False}
        if of == 'partner' and name == 'same_company_registry_partner_id':
            return {'show_address': False, 'show_vat': False}
        if of == 'partner' and name == 'parent_id':
            return {'default_is_company': True, 'default_user_id': partner.get('user_id'), 'show_address': False}
        if of == 'partner' and name == 'state_id':
            return {'country_id': partner.get('country_id'), 'default_country_id': partner.get('country_id'), 'zip': partner.get('zip')}
        if of == 'partner' and name == 'child_ids':
            return {'default_parent_id': partner['id'], 'default_street': partner.get('street'), 'default_street2': partner.get('street2'), 'default_city': partner.get('city'), 'default_state_id': partner.get('state_id'), 'default_zip': partner.get('zip'), 'default_country_id': partner.get('country_id'), 'default_lang': partner.get('lang'), 'default_user_id': partner.get('user_id'), 'default_type': partner.get('is_company') and 'contact' or 'other'}
        if of == 'partner' and name == 'bank_ids':
            return {'default_partner_id': partner['id']}
        if of == 'child_ids' and name == 'email':
            return {'gravatar_image': True}
        if of == 'child_ids' and name == 'state_id':
            return {'country_id': line.get('country_id'), 'default_country_id': line.get('country_id'), 'zip': line.get('zip')}
        return {}
