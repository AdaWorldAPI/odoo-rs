# account.report_payment_receipt, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'account.report_payment_receipt',
    'ref_name': 'account.report_payment_receipt',
    'snippet_lang': False}
code = None
def template_account_report_payment_receipt_t_call_0(self, values):
    # element: '/t/t' , '<t t-call="web.html_container"/>'
    # element: '/t/t/t' , '<t t-foreach="docs" t-as="o"/>'
    yield ''
    template_account_report_payment_receipt_t_foreach_1 = ((values.get('docs'))) or []
    if isinstance(template_account_report_payment_receipt_t_foreach_1, Sized):
        values['o_size'] = template_account_report_payment_receipt_size_2 = len(template_account_report_payment_receipt_t_foreach_1)
    elif (template_account_report_payment_receipt_t_foreach_1).__class__ == int:
        values['o_size'] = template_account_report_payment_receipt_size_2 = template_account_report_payment_receipt_t_foreach_1
        template_account_report_payment_receipt_t_foreach_1 = range(template_account_report_payment_receipt_size_2)
    else:
        template_account_report_payment_receipt_size_2 = None
    template_account_report_payment_receipt_has_value_3 = False
    if isinstance(template_account_report_payment_receipt_t_foreach_1, Mapping):
        template_account_report_payment_receipt_t_foreach_1 = template_account_report_payment_receipt_t_foreach_1.items()
        template_account_report_payment_receipt_has_value_3 = True
    for index, item in enumerate(template_account_report_payment_receipt_t_foreach_1):
        values['o_index'] = index
        if template_account_report_payment_receipt_has_value_3:
            values['o'], values['o_value'] = item
        else:
            values['o'] = values['o_value'] = item
        values['o_first'] = values['o_index'] == 0
        if template_account_report_payment_receipt_size_2 is not None:
            values['o_last'] = index + 1 == template_account_report_payment_receipt_size_2
        values['o_odd'] = index % 2
        values['o_even'] = not values['o_odd']
        values['o_parity'] = 'odd' if values['o_odd'] else 'even'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/t/t[1]' , '<t t-set="lang" t-value="o.partner_id.lang or o.company_id.partner_id.lang"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['lang'] = ((values['o'].partner_id.lang or values['o'].company_id.partner_id.lang))
        # element: '/t/t/t/t[2]' , '<t t-call="account.report_payment_receipt_document" t-lang="lang"/>'
        # element: '/t/t/t/t[2]' , '<t t-call="account.report_payment_receipt_document" t-inner-content="True" t-options-lang="lang"/>'
        values['__qweb_options__'] = {'lang':((values.get('lang')))}
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_values = { 0: '' }
        template = 'account.report_payment_receipt_document'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t/t/t[2]', '<t t-call="account.report_payment_receipt_document" t-inner-content="True" t-options-lang="lang"/>'))
        attrs = values['__qweb_attrs__'] = {}
        attrs = values['__qweb_attrs__'] = {}
        yield ''
    yield '\n        '
def template_account_report_payment_receipt_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t' , '<t t-call="web.html_container"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_payment_receipt', 'template_account_report_payment_receipt_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t', '<t t-call="web.html_container"/>')))
        t_call_values = { 0: qwebContent}
        template = 'web.html_container'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t', '<t t-call="web.html_container"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
def template_account_report_payment_receipt(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account.report_payment_receipt'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account.report_payment_receipt'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account.report_payment_receipt'] = code
    yield from template_account_report_payment_receipt_content(self, values)
template_functions = {
    'template_account_report_payment_receipt_t_call_0': template_account_report_payment_receipt_t_call_0,
    'template_account_report_payment_receipt_content': template_account_report_payment_receipt_content,
    'template_account_report_payment_receipt': template_account_report_payment_receipt,
}
