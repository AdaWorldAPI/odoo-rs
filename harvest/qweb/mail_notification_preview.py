# mail.notification_preview, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'mail.notification_preview',
    'ref_name': 'mail.notification_preview',
    'snippet_lang': False}
code = None
def template_mail_notification_preview_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['mail.notification_preview']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/div/t[1]' , '<t t-if="tracking_values"/>'
        yield '\n<div style="display: none; max-height: 0px; overflow: hidden; color:#fff; font-size:0px; line-height:0px">'
        if ((values.get('tracking_values'))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/t[1]/t[1]' , '<t t-out="tracking_values[0][0]"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n        '
            content = ((values['tracking_values'][0][0]))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[1]/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="tracking_values[0][0]"/>'
                    yield content
                else:
                    yield str(escape(content))
            # element: '/t/div/t[1]/t[2]' , '<t t-out="tracking_values[0][1]"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ': '
            content = ((values['tracking_values'][0][1]))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[1]/t[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="tracking_values[0][1]"/>'
                    yield content
                else:
                    yield str(escape(content))
            # element: '/t/div/t[1]/t[3]' , '<t t-out="tracking_values[0][2]"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ' → '
            content = ((values['tracking_values'][0][2]))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[1]/t[3]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="tracking_values[0][2]"/>'
                    yield content
                else:
                    yield str(escape(content))
            # element: '/t/div/t[1]/t[4]' , '<t t-if="len(tracking_values) &gt; 1"/>'
            yield ''
            if ((len(values.get('tracking_values')) > 1)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n         |...'
            # element: '/t/div/t[1]/t[5]' , '<t t-if="message.preview"/>'
            yield ''
            if ((values['message'].preview)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n         | '
            yield ''
        # element: '/t/div/t[2]' , '<t t-if="subtype_internal"/>'
        yield ''
        if ((values.get('subtype_internal'))):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('mail.notification_preview', lang, '\n    Internal communication: ')
        # element: '/t/div/t[3]' , '<t t-out="message.preview"/>'
        attrs = values['__qweb_attrs__'] = {}
        content = ((values['message'].preview))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[3]'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-out="message.preview"/>'
                yield content
            else:
                yield str(escape(content))
        # element: '/t/div/t[4]' , '<t t-out="\'͏ \u200b \' * 140"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n    \n    '
        content = (('͏ ​ ' * 140))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[4]'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-out="\'͏ \u200b \' * 140"/>'
                yield content
            else:
                yield str(escape(content))
        yield '\n</div>'
def template_mail_notification_preview(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'mail.notification_preview'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['mail.notification_preview'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['mail.notification_preview'] = code
    yield from template_mail_notification_preview_content(self, values)
template_functions = {
    'template_mail_notification_preview_content': template_mail_notification_preview_content,
    'template_mail_notification_preview': template_mail_notification_preview,
}
