# web.external_layout, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'web.external_layout',
    'ref_name': 'web.external_layout',
    'snippet_lang': False}
code = None
def template_web_external_layout_t_call_0(self, values):
    # element: '/t/t[3]' , '<t t-if="company.external_report_layout_id" t-call="{{company.external_report_layout_id.sudo().key}}"/>'
    # element: '/t/t[3]/t' , '<t t-out="0"/>'
    attrs = values['__qweb_attrs__'] = {}
    if True:
        yield values.get(0, '')
    yield ''
def template_web_external_layout_t_call_1(self, values):
    # element: '/t/t[4]' , '<t t-else="else" t-call="web.external_layout_standard" t-else-valid="True"/>'
    # element: '/t/t[4]/t' , '<t t-out="0"/>'
    attrs = values['__qweb_attrs__'] = {}
    if True:
        yield values.get(0, '')
    yield ''
def template_web_external_layout_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t[1]' , '<t t-if="not o" t-set="o" t-value="doc"/>'
        yield ''
        if ((not values.get('o'))):
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['o'] = ((values.get('doc')))
        # element: '/t/t[2]' , '<t t-if="not company"/>'
        yield '\n'
        if ((not values.get('company'))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t[2]/t[1]' , '<t t-if="company_id"/>'
            yield '\n            '
            if ((values.get('company_id'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t[2]/t[1]/t' , '<t t-set="company" t-value="company_id"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['company'] = ((values.get('company_id')))
                yield ''
            else:
                # element: '/t/t[2]/t[2]' , '<t t-elif="o and \'company_id\' in o and o.company_id.sudo()" t-else-valid="True"/>'
                if ((values.get('o') and 'company_id' in values.get('o') and values['o'].company_id.sudo())):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t[2]/t[2]/t' , '<t t-set="company" t-value="o.company_id.sudo()"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['company'] = ((values['o'].company_id.sudo()))
                    yield ''
                else:
                    # element: '/t/t[2]/t[3]' , '<t t-else="else" t-else-valid="True"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t[2]/t[3]/t' , '<t t-set="company" t-value="res_company"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['company'] = ((values.get('res_company')))
                    yield ''
            yield ''
        # element: '/t/t[3]' , '<t t-if="company.external_report_layout_id" t-call="{{company.external_report_layout_id.sudo().key}}"/>'
        yield '\n'
        if ((values['company'].external_report_layout_id)):
            yield ''
            t_call_options = values.pop('__qweb_options__', {})
            t_call_content_values = values.copy()
            qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'web.external_layout', 'template_web_external_layout_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t[3]', '<t t-if="company.external_report_layout_id" t-call="{{company.external_report_layout_id.sudo().key}}"/>')))
            t_call_values = { 0: qwebContent}
            template = '%s' % (self._compile_to_str(((values['company'].external_report_layout_id.sudo().key))),)
            if template.isnumeric():
                template = int(template)
            yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t[3]', '<t t-if="company.external_report_layout_id" t-call="{{company.external_report_layout_id.sudo().key}}"/>'))
            attrs = values['__qweb_attrs__'] = {}
        else:
            # element: '/t/t[4]' , '<t t-else="else" t-call="web.external_layout_standard" t-else-valid="True"/>'
            yield ''
            t_call_options = values.pop('__qweb_options__', {})
            t_call_content_values = values.copy()
            qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'web.external_layout', 'template_web_external_layout_t_call_1', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t[4]', '<t t-else="else" t-call="web.external_layout_standard" t-else-valid="True"/>')))
            t_call_values = { 0: qwebContent}
            template = 'web.external_layout_standard'
            yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t[4]', '<t t-else="else" t-call="web.external_layout_standard" t-else-valid="True"/>'))
            attrs = values['__qweb_attrs__'] = {}
        yield '\n'
def template_web_external_layout(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'web.external_layout'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['web.external_layout'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['web.external_layout'] = code
    yield from template_web_external_layout_content(self, values)
template_functions = {
    'template_web_external_layout_t_call_0': template_web_external_layout_t_call_0,
    'template_web_external_layout_t_call_1': template_web_external_layout_t_call_1,
    'template_web_external_layout_content': template_web_external_layout_content,
    'template_web_external_layout': template_web_external_layout,
}
