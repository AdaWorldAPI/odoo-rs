# account.email_template_edi_invoice@zh_HK, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'zh_HK',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'etree._Element',
    'ref_name': None,
    'snippet_lang': False}
code = None
def template_account_email_template_edi_invoice_zh_HK_content(self, values):
        # element: '/div/div/p/t[1]' , '<t t-if="object.partner_id.parent_id"/>'
        yield '<div><div style="margin: 0px; padding: 0px;">\n    <p style="margin: 0px; padding: 0px; font-size: 13px;">'
        if ((values['object'].partner_id.parent_id)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[1]/t[1]' , '<t t-if="object.partner_id.name"/>'
            yield ''
            if ((values['object'].partner_id.name)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/div/div/p/t[1]/t[1]/t[1]' , '<t t-out="object.partner_id.name"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                '
                content = ((values['object'].partner_id.name))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[1]/t[1]/t[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.partner_id.name"/>'
                        yield content
                    else:
                        yield str(escape(content))
                else:
                    yield 'Brandon Freeman'
                # element: '/div/div/p/t[1]/t[1]/t[2]' , '<t t-out="object.partner_id.parent_id.name or \'\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ' ('
                content = ((values['object'].partner_id.parent_id.name or ''))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[1]/t[1]/t[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.partner_id.parent_id.name or \'\'"/>'
                        yield content
                    else:
                        yield str(escape(content))
                else:
                    yield 'Azure Interior'
                yield ') '
            else:
                # element: '/div/div/p/t[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/div/div/p/t[1]/t[2]/t' , '<t t-out="object.partner_id.parent_id.name or \'\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                '
                content = ((values['object'].partner_id.parent_id.name or ''))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[1]/t[2]/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.partner_id.parent_id.name or \'\'"/>'
                        yield content
                    else:
                        yield str(escape(content))
                else:
                    yield 'Azure Interior'
                yield ' '
            yield ''
        else:
            # element: '/div/div/p/t[2]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[2]/t' , '<t t-out="object.partner_id.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n            '
            content = ((values['object'].partner_id.name or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.partner_id.name or \'\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Brandon Freeman'
            yield ' '
        # element: '/div/div/p/t[3]' , '<t t-if="object.name"/>'
        yield '\n        你好！\n        <br/><br/>\n        附上你的'
        if ((values['object'].name)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[3]/span' , '<span style="font-weight:bold;" t-out="object.name or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['style'] = 'font-weight:bold;'
            yield '\n            發票 '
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
                yield 'INV/2021/05/0005'
                yield '</span>'
            yield ''
        else:
            # element: '/div/div/p/t[4]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n            發票'
        # element: '/div/div/p/t[5]' , '<t t-if="object.invoice_origin"/>'
        yield ''
        if ((values['object'].invoice_origin)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[5]/t' , '<t t-out="object.invoice_origin or \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n            （參考編號： '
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
            yield '）'
        # element: '/div/div/p/span' , '<span style="font-weight:bold;" t-out="format_amount(object.amount_total, object.currency_id) or \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['style'] = 'font-weight:bold;'
        yield '\n        ，款項總額為 '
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
        yield '，\n        由 '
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
        # element: '/div/div/p/t[7]' , '<t t-if="object.payment_state in (\'paid\', \'in_payment\')"/>'
        yield ' 發出。'
        if ((values['object'].payment_state in ('paid', 'in_payment'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n            發票款項已全數繳清。'
        else:
            # element: '/div/div/p/t[8]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[8]/t' , '<t t-if="object.payment_reference"/>'
            yield '\n            請盡快付款。'
            if ((values['object'].payment_reference)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/div/div/p/t[8]/t/t' , '<t t-if="object.partner_bank_id"/>'
                yield '\n                <br/><br/>'
                if ((values['object'].partner_bank_id)):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/div/div/p/t[8]/t/t/strong' , '<strong t-out="object.partner_bank_id.acc_number"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                    以賬戶 '
                    content = ((values['object'].partner_bank_id.acc_number))
                    if content is not None and content is not False:
                        yield '<strong'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'strong'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        yield '>'
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[8]/t/t/strong'
                            self.env.context['_qweb_error_path_xml'][2] = '<strong t-out="object.partner_bank_id.acc_number"/>'
                            yield content
                        else:
                            yield str(escape(content))
                        yield '</strong>'
                    yield ''
                # element: '/div/div/p/t[8]/t/strong' , '<strong t-out="object.payment_reference or \'\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                付款時，請註明以下資料：'
                content = ((values['object'].payment_reference or ''))
                if content is not None and content is not False:
                    yield '<strong'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'strong'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[8]/t/strong'
                        self.env.context['_qweb_error_path_xml'][2] = '<strong t-out="object.payment_reference or \'\'"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</strong>'
                else:
                    yield '<strong'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'strong'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    yield 'INV/2021/05/0005'
                    yield '</strong>'
                yield '\n                。'
            yield ''
        # element: '/div/div/p/t[9]' , '<t t-if="hasattr(object, \'timesheet_count\') and object.timesheet_count"/>'
        yield ''
        if ((values['hasattr'](values.get('object'), 'timesheet_count') and values['object'].timesheet_count)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/div/div/p/t[9]/a' , '<a t-att-href="\'/my/timesheets?search_in=invoice&amp;search=%s\' % object.name"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['href'] = (('/my/timesheets?search_in=invoice&search=%s' % values['object'].name))
            yield '\n            <br/><br/>\n            註：你可登入<a'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>客戶頁面</a>，查看你的工時表。'
        # element: '/div/div/p/t[10]' , '<t t-if="not is_html_empty(object.invoice_user_id.signature)" data-o-mail-quote-container="1"/>'
        yield '\n        <br/><br/>\n        如有疑問，歡迎聯絡我們。'
        if ((not values['is_html_empty'](values['object'].invoice_user_id.signature))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['data-o-mail-quote-container'] = '1'
            # element: '/div/div/p/t[10]/div/t' , '<t t-out="object.invoice_user_id.signature or \'\'" data-o-mail-quote="1"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['data-o-mail-quote'] = '1'
            yield '\n            <br/><br/>\n            <div data-o-mail-quote="1">--<br data-o-mail-quote="1"/>'
            content = ((values['object'].invoice_user_id.signature or ''))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/div/div/p/t[10]/div/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="object.invoice_user_id.signature or \'\'" data-o-mail-quote="1"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield 'Mitchell Admin'
            yield '</div>'
        yield '\n    </p>\n</div>\n            </div>'
def template_account_email_template_edi_invoice_zh_HK(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = None
        values['viewid'] = 'etree._Element'
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['etree._Element'] = self.env.context['__qweb_loaded_options'][None] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['etree._Element'] = self.env.context['__qweb_loaded_codes'][None] = code
    yield from template_account_email_template_edi_invoice_zh_HK_content(self, values)
template_functions = {
    'template_account_email_template_edi_invoice_zh_HK_content': template_account_email_template_edi_invoice_zh_HK_content,
    'template_account_email_template_edi_invoice_zh_HK': template_account_email_template_edi_invoice_zh_HK,
}
