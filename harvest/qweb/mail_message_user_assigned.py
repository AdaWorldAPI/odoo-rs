# mail.message_user_assigned, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent
from odoo_rs import template_text

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'mail.message_user_assigned',
    'ref_name': 'mail.message_user_assigned',
    'snippet_lang': False}
code = None
def template_mail_message_user_assigned_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['mail.message_user_assigned']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/span[1]/t' , '<t t-esc="object.user_id.sudo().name"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('mail.message_user_assigned', lang, '\n    <span>Dear ')
        content = ((values['object'].user_id.sudo().name))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/span[1]/t'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="object.user_id.sudo().name"/>'
                yield content
            else:
                yield str(escape(content))
        # element: '/t/span[2]/t[1]' , '<t t-esc="model_description or \'document\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('mail.message_user_assigned', lang, ',</span>\n    <br/><br/>\n    <span style="margin-top: 8px;">You have been assigned to the ')
        content = ((values.get('model_description') or 'document'))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/span[2]/t[1]'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="model_description or \'document\'"/>'
                yield content
            else:
                yield str(escape(content))
        # element: '/t/span[2]/t[2]' , '<t t-esc="object.display_name"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ' '
        content = ((values['object'].display_name))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/span[2]/t[2]'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="object.display_name"/>'
                yield content
            else:
                yield str(escape(content))
        yield '.</span>\n    <br/>'
def template_mail_message_user_assigned(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'mail.message_user_assigned'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['mail.message_user_assigned'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['mail.message_user_assigned'] = code
    yield from template_mail_message_user_assigned_content(self, values)
template_functions = {
    'template_mail_message_user_assigned_content': template_mail_message_user_assigned_content,
    'template_mail_message_user_assigned': template_mail_message_user_assigned,
}
