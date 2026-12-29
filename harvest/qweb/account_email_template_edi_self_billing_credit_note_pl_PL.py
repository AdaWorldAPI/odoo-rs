# account.email_template_edi_self_billing_credit_note@pl_PL, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'pl_PL',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'etree._Element',
    'ref_name': None,
    'snippet_lang': False}
code = None
def template_account_email_template_edi_self_billing_credit_note_pl_PL_content(self, values):
        # element: '/div/div/p/t[1]' , '<t t-if="object.kontrahent_id.parent_id"/>'
        yield '<div><div style="margin: 0px; padding: 0px;">\n            <p style="margin: 0px; padding: 0px; font-size: 13px;">\n                Dzień dobry'
        if ((values['object'].kontrahent_id.parent_id)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[1]/t[1]' , '<t t-out="object.kontrahent_id.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                    '
            content = ((values['object'].kontrahent_id.name or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[1]/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.kontrahent_id.name or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Brandon Freeman'
            # element: '/div/div/p/t[1]/t[2]' , '<t t-out="object.kontrahent_id.parent_id.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ' ('
            content = ((values['object'].kontrahent_id.parent_id.name or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[1]/t[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.kontrahent_id.parent_id.name or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Azure Interior'
            yield '),'
        else:
            # element: '/div/div/p/t[2]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[2]/t' , '<t t-out="object.kontrahent_id.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                    '
            content = ((values['object'].kontrahent_id.name or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.kontrahent_id.name or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Brandon Freeman'
            yield ','
        # element: '/div/div/p/t[3]' , '<t t-if="object.name"/>'
        yield '\n                <br/><br/>\n                Oto Twoja'
        if ((values['object'].name)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[3]/span' , '<span style="font-weight:bold;" t-out="object.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['style'] = 'font-weight:bold;'
            yield '\n                    nota kredytowa w systemie samofakturowania '
            content = ((values['object'].name or ''))
            if content is not None and content is not False:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[3]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span style="font-weight:bold;" t-out="object.name or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            else:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield 'RINV/2021/05/0001'
                yield '</span>'
            yield ''
        else:
            # element: '/div/div/p/t[4]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                    nota kredytowa w systemie samofakturowania'
        # element: '/div/div/p/t[5]' , '<t t-if="object.invoice_origin"/>'
        yield ''
        if ((values['object'].invoice_origin)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[5]/t' , '<t t-out="object.invoice_origin or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                    (z numerem referencyjnym: '
            content = ((values['object'].invoice_origin or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[5]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.invoice_origin or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'SUB003'
            yield ')'
        # element: '/div/div/p/span' , '<span style="font-weight:bold;" t-out="format_amount(object.amount_total, object.currency_id) or \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['style'] = 'font-weight:bold;'
        yield '\n                na kwotę '
        content = ((values['format_amount'](values['object'].amount_total, values['object'].currency_id) or ''))
        if content is not None and content is not False:
            yield '<span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span style="font-weight:bold;" t-out="format_amount(object.amount_total, object.currency_id) or \'\'"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</span>'
        else:
            yield '<span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '$ 143,750.00'
            yield '</span>'
        # element: '/div/div/p/t[6]' , '<t t-out="object.company_id.name or \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                od '
        content = ((values['object'].company_id.name or ''))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[6]'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.company_id.name or \'\'"/>'
                yield content
            else:
                yield str(escape(content))
        else:
            yield 'YourCompany'
        # element: '/div/div/p/t[7]' , '<t t-if="not is_html_empty(object.invoice_user_id.signature)" data-o-mail-quote-container="1"/>'
        yield '.\n                <br/><br/>\n                Jeśli masz jakiekolwiek pytania, nie wahaj się z nami skontaktować.'
        if ((not values['is_html_empty'](values['object'].invoice_user_id.signature))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['data-o-mail-quote-container'] = '1'
            # element: '/div/div/p/t[7]/div/t' , '<t t-out="object.invoice_user_id.signature or \'\'" data-o-mail-quote="1"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['data-o-mail-quote'] = '1'
            yield '\n                    <br/><br/>\n                    <div data-o-mail-quote="1">--<br data-o-mail-quote="1"/>'
            content = ((values['object'].invoice_user_id.signature or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[7]/div/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.invoice_user_id.signature or \'\'" data-o-mail-quote="1"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Mitchell Admin'
            yield '</div>'
        yield '\n            </p>\n        </div>\n                    </div>'
def template_account_email_template_edi_self_billing_credit_note_pl_PL(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = None
        values['viewid'] = 'etree._Element'
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['etree._Element'] = self.env.context['__qweb_loaded_options'][None] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['etree._Element'] = self.env.context['__qweb_loaded_codes'][None] = code
    yield from template_account_email_template_edi_self_billing_credit_note_pl_PL_content(self, values)
template_functions = {
    'template_account_email_template_edi_self_billing_credit_note_pl_PL_content': template_account_email_template_edi_self_billing_credit_note_pl_PL_content,
    'template_account_email_template_edi_self_billing_credit_note_pl_PL': template_account_email_template_edi_self_billing_credit_note_pl_PL,
}
