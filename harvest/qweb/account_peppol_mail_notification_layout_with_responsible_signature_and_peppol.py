# account_peppol.mail_notification_layout_with_responsible_signature_and_peppol, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'account_peppol.mail_notification_layout_with_responsible_signature_and_peppol',
    'ref_name': 'account_peppol.mail_notification_layout_with_responsible_signature_and_peppol',
    'snippet_lang': False}
code = None
def template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['account_peppol.mail_notification_layout_with_responsible_signature_and_peppol']['lang']
        # element: '/t' , '<t name="Mail: mail notification layout template"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'Mail: mail notification layout template'
        # element: '/t/html' , '<html t-att-lang="lang"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['lang'] = ((values.get('lang')))
        yield '\n<html'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'html'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/html/body/t[1]' , '<t t-set="subtype_internal" t-value="subtype and subtype.internal"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n<head>\n    <meta http-equiv="Content-Type" content="text/html charset=UTF-8"/>\n</head>\n<body style="font-family:Verdana, Arial,sans-serif; color: #454748;">'
        values['subtype_internal'] = ((values.get('subtype') and values['subtype'].internal))
        # element: '/t/html/body/t[2]' , '<t t-set="show_header" t-value="email_notification_force_header or (     email_notification_allow_header and has_button_access)"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['show_header'] = ((values.get('email_notification_force_header') or (values.get('email_notification_allow_header') and values.get('has_button_access'))))
        # element: '/t/html/body/t[3]' , '<t t-set="show_footer" t-value="email_notification_force_footer or (     email_notification_allow_footer and show_header and author_user and author_user._is_internal())"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['show_footer'] = ((values.get('email_notification_force_footer') or (values.get('email_notification_allow_footer') and values.get('show_header') and values.get('author_user') and values['author_user']._is_internal())))
        # element: '/t/html/body/t[4]' , '<t t-call="mail.notification_preview"/>'
        yield '\n'
        t_call_options = values.pop('__qweb_options__', {})
        t_call_values = { 0: '' }
        template = 'mail.notification_preview'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/html/body/t[4]', '<t t-call="mail.notification_preview"/>'))
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/html/body/div/div[1]' , '<div t-if="show_header and has_button_access" itemscope="itemscope" itemtype="http://schema.org/EmailMessage"/>'
        yield '\n<div style="max-width: 900px; width: 100%;">'
        if ((values.get('show_header') and values.get('has_button_access'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemscope'] = 'itemscope'
            attrs['itemtype'] = 'http://schema.org/EmailMessage'
            yield '\n<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[1]/div/link[1]' , '<link itemprop="target" t-att-href="button_access[\'url\']"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'target'
            attrs['href'] = ((values['button_access']['url']))
            yield '>\n    <div itemprop="potentialAction" itemscope="itemscope" itemtype="http://schema.org/ViewAction">\n        <link'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'link'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[1]/div/link[2]' , '<link itemprop="url" t-att-href="button_access[\'url\']"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'url'
            attrs['href'] = ((values['button_access']['url']))
            yield '/>\n        <link'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'link'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[1]/div/meta' , '<meta itemprop="name" t-att-content="button_access[\'title\']"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'name'
            attrs['content'] = ((values['button_access']['title']))
            yield '/>\n        <meta'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'meta'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '/>\n    </div>\n</div>'
        # element: '/t/html/body/div/div[2]' , '<div t-if="show_header and (subtitles or has_button_access or not is_discussion)" summary="o_mail_notification" style="padding: 0px;"/>'
        yield ''
        if ((values.get('show_header') and (values.get('subtitles') or values.get('has_button_access') or not values.get('is_discussion')))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['summary'] = 'o_mail_notification'
            attrs['style'] = 'padding: 0px;'
            yield '\n<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[1]' , '<td t-if="has_button_access" t-att-style="\'border-radius: 3px; text-align: center; background: \' + (company.email_secondary_color or \'#875A7B\') + \';\'"/>'
            yield '>\n    <table role="presentation" cellspacing="0" cellpadding="0" border="0" style="width: 100%; margin-top: 5px;">\n        <tbody>\n            <tr>\n                <td valign="center" style="white-space:nowrap;">\n                    <table cellspacing="0" cellpadding="0" border="0">\n                        <tbody>\n                            <tr>'
            if ((values.get('has_button_access'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = (('border-radius: 3px; text-align: center; background: ' + (values['company'].email_secondary_color or '#875A7B') + ';'))
                yield '\n                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[1]/a' , '<a t-att-href="button_access[\'url\']" t-att-style="\'font-size: 12px; color: \' + (company.email_primary_color or \'#FFFFFF\') + \'; display: block; padding: 8px 12px 11px; text-decoration: none !important; font-weight: bold;\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['href'] = ((values['button_access']['url']))
                attrs['style'] = (('font-size: 12px; color: ' + (values['company'].email_primary_color or '#FFFFFF') + '; display: block; padding: 8px 12px 11px; text-decoration: none !important; font-weight: bold;'))
                yield '>\n                                    <a'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'a'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[1]/a/t' , '<t t-out="button_access[\'title\']"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                                        '
                content = ((values['button_access']['title']))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[1]/a/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="button_access[\'title\']"/>'
                        yield content
                    else:
                        yield str(escape(content))
                yield '\n                                    </a>\n                                </td>'
            # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[2]' , '<td t-if="has_button_access"/>'
            yield ''
            if ((values.get('has_button_access'))):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>&nbsp;&nbsp;</td>'
            # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[3]' , '<td t-if="subtitles" style="font-size: 12px;"/>'
            yield ''
            if ((values.get('subtitles'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'font-size: 12px;'
                yield '\n                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[3]/t' , '<t t-foreach="subtitles" t-as="subtitle"/>'
                yield '>'
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0 = ((values.get('subtitles'))) or []
                if isinstance(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0, Sized):
                    values['subtitle_size'] = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1 = len(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0)
                elif (template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0).__class__ == int:
                    values['subtitle_size'] = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1 = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0
                    template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0 = range(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1)
                else:
                    template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1 = None
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_2 = False
                if isinstance(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0, Mapping):
                    template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0 = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0.items()
                    template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_2 = True
                for index, item in enumerate(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_0):
                    values['subtitle_index'] = index
                    if template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_2:
                        values['subtitle'], values['subtitle_value'] = item
                    else:
                        values['subtitle'] = values['subtitle_value'] = item
                    values['subtitle_first'] = values['subtitle_index'] == 0
                    if template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1 is not None:
                        values['subtitle_last'] = index + 1 == template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_1
                    values['subtitle_odd'] = index % 2
                    values['subtitle_even'] = not values['subtitle_odd']
                    values['subtitle_parity'] = 'odd' if values['subtitle_odd'] else 'even'
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[3]/t/span' , '<span t-attf-style="{{ \'font-weight:bold;\' if subtitle_first else \'\' }}" t-out="subtitle"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['style'] = '%s' % (self._compile_to_str((('font-weight:bold;' if values.get('subtitle_first') else ''))),)
                    yield '\n                                        '
                    content = ((values.get('subtitle')))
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[3]/t/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-attf-style="{{ \'font-weight:bold;\' if subtitle_first else \'\' }}" t-out="subtitle"/>'
                            yield content
                        else:
                            yield str(escape(content))
                        yield '</span>'
                    # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[3]/t/br' , '<br t-if="not subtitle_last"/>'
                    yield ''
                    if ((not values.get('subtitle_last'))):
                        yield '\n                                        <br/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                yield '\n                                </td>'
            else:
                # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[4]' , '<td t-else="" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[4]/span' , '<span style="font-weight:bold;" t-out="record_name or (message.record_name and message.record_name.replace(\'/\',\'-\')) or \'\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'font-weight:bold;'
                yield '>'
                content = ((values.get('record_name') or (values['message'].record_name and values['message'].record_name.replace('/','-')) or ''))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[2]/table/tbody/tr[1]/td/table/tbody/tr/td[4]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span style="font-weight:bold;" t-out="record_name or (message.record_name and message.record_name.replace(\'/\',\'-\')) or \'\'"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                yield '<br/></td>'
            yield '\n\n                            </tr>\n                        </tbody>\n                    </table>\n                </td>\n            </tr>\n            <tr>\n                <td valign="center">\n                    <hr width="100%" style="background-color:rgb(204,204,204);border:medium none;clear:both;display:block;font-size:0px;min-height:1px;line-height:0;margin: 10px 0px;"/>\n                </td>\n            </tr>\n        </tbody>\n    </table>\n</div>'
        # element: '/t/html/body/div/div[3]' , '<div t-out="message.body" style="font-size: 13px;"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['style'] = 'font-size: 13px;'
        yield '\n\n'
        content = ((values['message'].body))
        if content is not None and content is not False:
            yield '<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[3]'
                self.env.context['_qweb_error_path_xml'][2] = '<div t-out="message.body" style="font-size: 13px;"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</div>'
        # element: '/t/html/body/div/ul' , '<ul t-if="tracking_values"/>'
        yield ''
        if ((values.get('tracking_values'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n<ul'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'ul'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/ul/t' , '<t t-foreach="tracking_values" t-as="tracking"/>'
            yield '>'
            template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3 = ((values.get('tracking_values'))) or []
            if isinstance(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3, Sized):
                values['tracking_size'] = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4 = len(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3)
            elif (template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3).__class__ == int:
                values['tracking_size'] = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4 = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3 = range(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4)
            else:
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4 = None
            template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_5 = False
            if isinstance(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3, Mapping):
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3 = template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3.items()
                template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_5 = True
            for index, item in enumerate(template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_t_foreach_3):
                values['tracking_index'] = index
                if template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_has_value_5:
                    values['tracking'], values['tracking_value'] = item
                else:
                    values['tracking'] = values['tracking_value'] = item
                values['tracking_first'] = values['tracking_index'] == 0
                if template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4 is not None:
                    values['tracking_last'] = index + 1 == template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_size_4
                values['tracking_odd'] = index % 2
                values['tracking_even'] = not values['tracking_odd']
                values['tracking_parity'] = 'odd' if values['tracking_odd'] else 'even'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/html/body/div/ul/t/li/t[1]' , '<t t-out="tracking[0]"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n        <li>'
                content = ((values['tracking'][0]))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/ul/t/li/t[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="tracking[0]"/>'
                        yield content
                    else:
                        yield str(escape(content))
                # element: '/t/html/body/div/ul/t/li/t[2]' , '<t t-if="tracking[1]" t-out="tracking[1]"/>'
                yield ': '
                if ((values['tracking'][1])):
                    attrs = values['__qweb_attrs__'] = {}
                    content = ((values['tracking'][1]))
                    if content is not None and content is not False:
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/ul/t/li/t[2]'
                            self.env.context['_qweb_error_path_xml'][2] = '<t t-if="tracking[1]" t-out="tracking[1]"/>'
                            yield content
                        else:
                            yield str(escape(content))
                else:
                    # element: '/t/html/body/div/ul/t/li/em[1]' , '<em t-else="" t-else-valid="True"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '<em'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'em'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>None</em>')
                # element: '/t/html/body/div/ul/t/li/t[3]' , '<t t-if="tracking[2]" t-out="tracking[2]"/>'
                yield ' → '
                if ((values['tracking'][2])):
                    attrs = values['__qweb_attrs__'] = {}
                    content = ((values['tracking'][2]))
                    if content is not None and content is not False:
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/ul/t/li/t[3]'
                            self.env.context['_qweb_error_path_xml'][2] = '<t t-if="tracking[2]" t-out="tracking[2]"/>'
                            yield content
                        else:
                            yield str(escape(content))
                else:
                    # element: '/t/html/body/div/ul/t/li/em[2]' , '<em t-else="" t-else-valid="True"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '<em'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'em'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>None</em>')
                yield '</li>'
            yield '\n</ul>'
        # element: '/t/html/body/div/t' , '<t class="o_signature"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'o_signature'
        # element: '/t/html/body/div/t/div' , '<div t-if="email_add_signature and record and \'user_id\' in record and record.user_id and not record.env.user._is_superuser() and not is_html_empty(record.user_id.sudo().signature)" t-out="record.user_id.sudo().signature" class="o_signature" style="font-size: 13px;"/>'
        yield '\n'
        if ((values.get('email_add_signature') and values.get('record') and 'user_id' in values.get('record') and values['record'].user_id and not values['record'].env.user._is_superuser() and not values['is_html_empty'](values['record'].user_id.sudo().signature))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'o_signature'
            attrs['style'] = 'font-size: 13px;'
            yield '\n                    '
            content = ((values['record'].user_id.sudo().signature))
            if content is not None and content is not False:
                yield '<div'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'div'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/t/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-if="email_add_signature and record and \'user_id\' in record and record.user_id and not record.env.user._is_superuser() and not is_html_empty(record.user_id.sudo().signature)" t-out="record.user_id.sudo().signature" class="o_signature" style="font-size: 13px;"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</div>'
        # element: '/t/html/body/div/div[4]' , '<div id="peppol_status" t-if="peppol_info" style="font-size: 13px;"/>'
        yield '\n                '
        if ((values.get('peppol_info'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['id'] = 'peppol_status'
            attrs['style'] = 'font-size: 13px;'
            yield '\n                <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[4]/t[1]' , '<t t-if="peppol_info[\'is_peppol_sent\']"/>'
            yield '>\n                    <br/><br/>'
            if ((values['peppol_info']['is_peppol_sent'])):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/html/body/div/div[4]/t[1]/i/b' , '<b t-attf-style="color: {{company.email_secondary_color or \'#875A7B\'}}"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'color: %s' % (self._compile_to_str(((values['company'].email_secondary_color or '#875A7B'))),)
                yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '\n                        <i style="color: #777">\n                            This invoice has also been <b')
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'b'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[4]/t[1]/i/b/t' , '<t t-out="peppol_info[\'network_name\']"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>sent via ')
                content = ((values['peppol_info']['network_name']))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[4]/t[1]/i/b/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="peppol_info[\'network_name\']"/>'
                        yield content
                    else:
                        yield str(escape(content))
                yield '</b>.\n                        </i>'
            # element: '/t/html/body/div/div[4]/t[2]' , '<t t-if="not peppol_info[\'is_peppol_sent\'] and not peppol_info[\'partner_on_peppol\'] and not peppol_info[\'is_partner_b2c\']"/>'
            yield ''
            if ((not values['peppol_info']['is_peppol_sent'] and not values['peppol_info']['partner_on_peppol'] and not values['peppol_info']['is_partner_b2c'])):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/html/body/div/div[4]/t[2]/i/t[1]' , '<t t-out="company.name"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                        <i style="color: #777">\n                            '
                content = ((values['company'].name))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[4]/t[2]/i/t[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="company.name"/>'
                        yield content
                    else:
                        yield str(escape(content))
                # element: '/t/html/body/div/div[4]/t[2]/i/b' , '<b t-attf-style="color: {{company.email_secondary_color or \'#875A7B\'}}"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'color: %s' % (self._compile_to_str(((values['company'].email_secondary_color or '#875A7B'))),)
                yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, ' uses <a target="_blank" href="https://www.odoo.com/app/invoicing">Odoo</a> to send invoices, but this one <b')
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'b'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/html/body/div/div[4]/t[2]/i/b/t' , '<t t-out="peppol_info[\'network_name\']"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>could not be sent via ')
                content = ((values['peppol_info']['network_name']))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[4]/t[2]/i/b/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="peppol_info[\'network_name\']"/>'
                        yield content
                    else:
                        yield str(escape(content))
                # element: '/t/html/body/div/div[4]/t[2]/i/t[2]' , '<t t-if="peppol_info[\'peppol_country\'] == \'BE\'"/>'
                yield '</b>.'
                if ((values['peppol_info']['peppol_country'] == 'BE')):
                    attrs = values['__qweb_attrs__'] = {}
                    yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, "\n                                <br/>\n                                In Belgium, electronic invoicing is <u>mandatory as of January 2026</u> - don't wait to register.")
                yield '\n                        </i>'
            yield '\n                </div>'
        # element: '/t/html/body/div/div[5]' , '<div t-if="show_footer" style="margin-top:16px;"/>'
        yield '\n            '
        if ((values.get('show_footer'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['style'] = 'margin-top:16px;'
            yield '\n<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[5]/b' , '<b t-out="company.name" style="font-size:11px;"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['style'] = 'font-size:11px;'
            yield '>\n    <hr width="100%" style="background-color:rgb(204,204,204);border:medium none;clear:both;display:block;font-size:0px;min-height:1px;line-height:0; margin: 16px 0px 4px 0px;"/>\n    '
            content = ((values['company'].name))
            if content is not None and content is not False:
                yield '<b'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'b'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[5]/b'
                    self.env.context['_qweb_error_path_xml'][2] = '<b t-out="company.name" style="font-size:11px;"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</b>'
            # element: '/t/html/body/div/div[5]/p/t[1]' , '<t t-out="company.phone"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '<br/>\n    <p style="color: #999999; margin-top:2px; font-size:11px;">\n        '
            content = ((values['company'].phone))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[5]/p/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="company.phone"/>'
                    yield content
                else:
                    yield str(escape(content))
            # element: '/t/html/body/div/div[5]/p/t[2]' , '<t t-if="company.email and company.phone"/>'
            yield ''
            if ((values['company'].email and values['company'].phone)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n         |'
            # element: '/t/html/body/div/div[5]/p/a[1]' , '<a t-if="company.email" t-att-href="\'mailto:%s\' % company.email" style="text-decoration:none; color: #999999;" t-out="company.email"/>'
            yield ''
            if ((values['company'].email)):
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'text-decoration:none; color: #999999;'
                attrs['href'] = (('mailto:%s' % values['company'].email))
                yield '\n        '
                content = ((values['company'].email))
                if content is not None and content is not False:
                    yield '<a'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'a'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[5]/p/a[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<a t-if="company.email" t-att-href="\'mailto:%s\' % company.email" style="text-decoration:none; color: #999999;" t-out="company.email"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</a>'
            # element: '/t/html/body/div/div[5]/p/t[3]' , '<t t-if="company.website and (company.phone or company.email)"/>'
            yield ''
            if ((values['company'].website and (values['company'].phone or values['company'].email))):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n         |'
            # element: '/t/html/body/div/div[5]/p/a[2]' , '<a t-if="company.website" t-att-href="\'%s\' % company.website" style="text-decoration:none; color: #999999;" t-out="company.website"/>'
            yield ''
            if ((values['company'].website)):
                attrs = values['__qweb_attrs__'] = {}
                attrs['style'] = 'text-decoration:none; color: #999999;'
                attrs['href'] = (('%s' % values['company'].website))
                yield '\n        '
                content = ((values['company'].website))
                if content is not None and content is not False:
                    yield '<a'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'a'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/html/body/div/div[5]/p/a[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<a t-if="company.website" t-att-href="\'%s\' % company.website" style="text-decoration:none; color: #999999;" t-out="company.website"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</a>'
            yield '\n    </p>\n</div>'
        # element: '/t/html/body/div/div[6]' , '<div t-if="show_footer" style="color: #555555; font-size:11px;"/>'
        yield ''
        if ((values.get('show_footer'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['style'] = 'color: #555555; font-size:11px;'
            yield '\n<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[6]/a' , '<a target="_blank" href="https://www.odoo.com?utm_source=db&amp;utm_medium=email" t-att-style="\'color: \' + (company.email_secondary_color or \'#875A7B\') + \';\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['target'] = '_blank'
            attrs['href'] = 'https://www.odoo.com?utm_source=db&utm_medium=email'
            attrs['style'] = (('color: ' + (values['company'].email_secondary_color or '#875A7B') + ';'))
            yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>\n    Powered by <a')
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/html/body/div/div[6]/span' , '<span t-if="show_unfollow" id="mail_unfollow"/>'
            yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>Odoo</a>')
            if ((values.get('show_unfollow'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['id'] = 'mail_unfollow'
                yield '\n    <span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield template_text('account_peppol.mail_notification_layout_with_responsible_signature_and_peppol', lang, '>\n        | <a href="/mail/unfollow" style="text-decoration:none; color:#555555;">Unfollow</a>\n    </span>')
            yield '\n</div>'
        yield '\n</div>\n</body></html>'
def template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account_peppol.mail_notification_layout_with_responsible_signature_and_peppol'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account_peppol.mail_notification_layout_with_responsible_signature_and_peppol'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account_peppol.mail_notification_layout_with_responsible_signature_and_peppol'] = code
    yield from template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_content(self, values)
template_functions = {
    'template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_content': template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol_content,
    'template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol': template_account_peppol_mail_notification_layout_with_responsible_signature_and_peppol,
}
