# account.report_invoice_with_payments, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'account.report_invoice_with_payments',
    'ref_name': 'account.report_invoice_with_payments',
    'snippet_lang': False}
code = None
def template_account_report_invoice_with_payments_t_call_0(self, values):
    # element: '/t/t' , '<t t-call="account.report_invoice"/>'
    # element: '/t/t/t' , '<t t-set="print_with_payments" t-value="True"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['print_with_payments'] = ((True))
    yield '\n            '
def template_account_report_invoice_with_payments_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t' , '<t t-call="account.report_invoice"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_with_payments', 'template_account_report_invoice_with_payments_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t', '<t t-call="account.report_invoice"/>')))
        t_call_values = { 0: qwebContent}
        str(qwebContent)
        new_values = {k: v for k, v in t_call_content_values.items() if k != 0 and k != '__qweb_attrs__' and values.get(k) is not v}
        t_call_values.update(new_values)
        template = 'account.report_invoice'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t', '<t t-call="account.report_invoice"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
def template_account_report_invoice_with_payments(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account.report_invoice_with_payments'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account.report_invoice_with_payments'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account.report_invoice_with_payments'] = code
    yield from template_account_report_invoice_with_payments_content(self, values)
template_functions = {
    'template_account_report_invoice_with_payments_t_call_0': template_account_report_invoice_with_payments_t_call_0,
    'template_account_report_invoice_with_payments_content': template_account_report_invoice_with_payments_content,
    'template_account_report_invoice_with_payments': template_account_report_invoice_with_payments,
}
