# web.html_container, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'web.html_container',
    'ref_name': 'web.html_container',
    'snippet_lang': False}
code = None
def template_web_html_container_t_call_0(self, values):
    # element: '/t/t[2]' , '<t t-call="web.report_layout"/>'
    # element: '/t/t[2]/t' , '<t t-out="0"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n            '
    if True:
        yield values.get(0, '')
    yield '\n        '
def template_web_html_container_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t[1]' , '<t t-set="body_classname" t-value="\'container\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['body_classname'] = (('container'))
        # element: '/t/t[2]' , '<t t-call="web.report_layout"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'web.html_container', 'template_web_html_container_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t[2]', '<t t-call="web.report_layout"/>')))
        t_call_values = { 0: qwebContent}
        template = 'web.report_layout'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t[2]', '<t t-call="web.report_layout"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
def template_web_html_container(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'web.html_container'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['web.html_container'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['web.html_container'] = code
    yield from template_web_html_container_content(self, values)
template_functions = {
    'template_web_html_container_t_call_0': template_web_html_container_t_call_0,
    'template_web_html_container_content': template_web_html_container_content,
    'template_web_html_container': template_web_html_container,
}
