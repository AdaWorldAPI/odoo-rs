# Which module a template is compiled in. By scripts/oracle/export_templates.py.
from odoo import models
from odoo_rs import template_key
from odoo_rs.qweb import account_document_tax_totals
from odoo_rs.qweb import account_document_tax_totals_company_currency_template
from odoo_rs.qweb import account_email_template_edi_credit_note
from odoo_rs.qweb import account_email_template_edi_credit_note_tr_TR
from odoo_rs.qweb import account_email_template_edi_credit_note_uz_UZ
from odoo_rs.qweb import account_email_template_edi_invoice
from odoo_rs.qweb import account_email_template_edi_invoice_tr_TR
from odoo_rs.qweb import account_email_template_edi_invoice_zh_HK
from odoo_rs.qweb import account_email_template_edi_self_billing_credit_note
from odoo_rs.qweb import account_email_template_edi_self_billing_credit_note_tr_TR
from odoo_rs.qweb import account_email_template_edi_self_billing_credit_note_uz_UZ
from odoo_rs.qweb import account_email_template_edi_self_billing_invoice
from odoo_rs.qweb import account_email_template_edi_self_billing_invoice_ko_KP
from odoo_rs.qweb import account_email_template_edi_self_billing_invoice_tr_TR
from odoo_rs.qweb import account_email_template_edi_self_billing_invoice_uz_UZ
from odoo_rs.qweb import account_report_invoice
from odoo_rs.qweb import account_report_invoice_document
from odoo_rs.qweb import account_report_invoice_document_l10n_din5008
from odoo_rs.qweb import account_report_invoice_with_payments
from odoo_rs.qweb import base_contact
from odoo_rs.qweb import base_contact_name
from odoo_rs.qweb import l10n_din5008_external_layout_din5008
from odoo_rs.qweb import web_address_layout
from odoo_rs.qweb import web_external_layout
from odoo_rs.qweb import web_external_layout_standard
from odoo_rs.qweb import web_html_container
from odoo_rs.qweb import web_report_layout


class IrQweb(models.AbstractModel):
    _inherit = 'ir.qweb'

    def _compile(self, template):
        # Refused unless the database has the template that was compiled.
        return TEMPLATES[template_key(self.env, template)]


TEMPLATES = {
    'account.document_tax_totals': (account_document_tax_totals.template_functions, 'template_account_document_tax_totals', account_document_tax_totals.template_options),
    'account.document_tax_totals_company_currency_template': (account_document_tax_totals_company_currency_template.template_functions, 'template_account_document_tax_totals_company_currency_template', account_document_tax_totals_company_currency_template.template_options),
    'account.email_template_edi_credit_note': (account_email_template_edi_credit_note.template_functions, 'template_account_email_template_edi_credit_note', account_email_template_edi_credit_note.template_options),
    'account.email_template_edi_credit_note@tr_TR': (account_email_template_edi_credit_note_tr_TR.template_functions, 'template_account_email_template_edi_credit_note_tr_TR', account_email_template_edi_credit_note_tr_TR.template_options),
    'account.email_template_edi_credit_note@uz_UZ': (account_email_template_edi_credit_note_uz_UZ.template_functions, 'template_account_email_template_edi_credit_note_uz_UZ', account_email_template_edi_credit_note_uz_UZ.template_options),
    'account.email_template_edi_invoice': (account_email_template_edi_invoice.template_functions, 'template_account_email_template_edi_invoice', account_email_template_edi_invoice.template_options),
    'account.email_template_edi_invoice@tr_TR': (account_email_template_edi_invoice_tr_TR.template_functions, 'template_account_email_template_edi_invoice_tr_TR', account_email_template_edi_invoice_tr_TR.template_options),
    'account.email_template_edi_invoice@zh_HK': (account_email_template_edi_invoice_zh_HK.template_functions, 'template_account_email_template_edi_invoice_zh_HK', account_email_template_edi_invoice_zh_HK.template_options),
    'account.email_template_edi_self_billing_credit_note': (account_email_template_edi_self_billing_credit_note.template_functions, 'template_account_email_template_edi_self_billing_credit_note', account_email_template_edi_self_billing_credit_note.template_options),
    'account.email_template_edi_self_billing_credit_note@tr_TR': (account_email_template_edi_self_billing_credit_note_tr_TR.template_functions, 'template_account_email_template_edi_self_billing_credit_note_tr_TR', account_email_template_edi_self_billing_credit_note_tr_TR.template_options),
    'account.email_template_edi_self_billing_credit_note@uz_UZ': (account_email_template_edi_self_billing_credit_note_uz_UZ.template_functions, 'template_account_email_template_edi_self_billing_credit_note_uz_UZ', account_email_template_edi_self_billing_credit_note_uz_UZ.template_options),
    'account.email_template_edi_self_billing_invoice': (account_email_template_edi_self_billing_invoice.template_functions, 'template_account_email_template_edi_self_billing_invoice', account_email_template_edi_self_billing_invoice.template_options),
    'account.email_template_edi_self_billing_invoice@ko_KP': (account_email_template_edi_self_billing_invoice_ko_KP.template_functions, 'template_account_email_template_edi_self_billing_invoice_ko_KP', account_email_template_edi_self_billing_invoice_ko_KP.template_options),
    'account.email_template_edi_self_billing_invoice@tr_TR': (account_email_template_edi_self_billing_invoice_tr_TR.template_functions, 'template_account_email_template_edi_self_billing_invoice_tr_TR', account_email_template_edi_self_billing_invoice_tr_TR.template_options),
    'account.email_template_edi_self_billing_invoice@uz_UZ': (account_email_template_edi_self_billing_invoice_uz_UZ.template_functions, 'template_account_email_template_edi_self_billing_invoice_uz_UZ', account_email_template_edi_self_billing_invoice_uz_UZ.template_options),
    'account.report_invoice': (account_report_invoice.template_functions, 'template_account_report_invoice', account_report_invoice.template_options),
    'account.report_invoice_document': (account_report_invoice_document.template_functions, 'template_account_report_invoice_document', account_report_invoice_document.template_options),
    'account.report_invoice_document@l10n_din5008': (account_report_invoice_document_l10n_din5008.template_functions, 'template_account_report_invoice_document', account_report_invoice_document_l10n_din5008.template_options),
    'account.report_invoice_with_payments': (account_report_invoice_with_payments.template_functions, 'template_account_report_invoice_with_payments', account_report_invoice_with_payments.template_options),
    'base.contact': (base_contact.template_functions, 'template_base_contact', base_contact.template_options),
    'base.contact_name': (base_contact_name.template_functions, 'template_base_contact_name', base_contact_name.template_options),
    'l10n_din5008.external_layout_din5008': (l10n_din5008_external_layout_din5008.template_functions, 'template_l10n_din5008_external_layout_din5008', l10n_din5008_external_layout_din5008.template_options),
    'web.address_layout': (web_address_layout.template_functions, 'template_web_address_layout', web_address_layout.template_options),
    'web.external_layout': (web_external_layout.template_functions, 'template_web_external_layout', web_external_layout.template_options),
    'web.external_layout_standard': (web_external_layout_standard.template_functions, 'template_web_external_layout_standard', web_external_layout_standard.template_options),
    'web.html_container': (web_html_container.template_functions, 'template_web_html_container', web_html_container.template_options),
    'web.report_layout': (web_report_layout.template_functions, 'template_web_report_layout', web_report_layout.template_options),
}
