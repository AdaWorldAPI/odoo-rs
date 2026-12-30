# l10n_din5008.external_layout_din5008, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'l10n_din5008.external_layout_din5008',
    'ref_name': 'l10n_din5008.external_layout_din5008',
    'snippet_lang': False}
code = None
def template_l10n_din5008_external_layout_din5008_t_set_0(self, values):
    # element: '/t/div/div[2]/table/tr/td[1]/t/t' , '<t t-set="address"/>'
    # element: '/t/div/div[2]/table/tr/td[1]/t/t/address' , '<address class="mb-0" t-field="o.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
    values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
    attrs = values['__qweb_attrs__'] = {}
    attrs['class'] = 'mb-0'
    yield '\n                        '
    field_attrs, content, force_display = self._get_field(((values['o'])), 'partner_id', 'o.partner_id', 'address', values.pop('__qweb_options__', {}), values)
    if values.get('__qweb_attrs__') is None:
        values['__qweb_attrs__'] = field_attrs
    else:
        values['__qweb_attrs__'].update(field_attrs)
    if content is not None and content is not False:
        content = self._compile_to_str(content)
    if content is not None and content is not False:
        yield '<address'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'address'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield '>'
        if isinstance(content, QwebContent):
            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
            self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/t/t/address'
            self.env.context['_qweb_error_path_xml'][2] = '<address class="mb-0" t-field="o.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
            yield content
        else:
            yield str(escape(content))
        yield '</address>'
    elif force_display:
        yield '<address'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'address'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield '>'
        yield '</address>'
    else: values.pop('__qweb_attrs__', None)
    yield '\n                    '
def template_l10n_din5008_external_layout_din5008_t_set_1(self, values):
    lang = self.env.context['__qweb_loaded_options']['l10n_din5008.external_layout_din5008']['lang']
    # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/t' , '<t t-set="default_vat_label"/>'
    yield template_text('l10n_din5008.external_layout_din5008', lang, 'Tax ID')
def template_l10n_din5008_external_layout_din5008_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['l10n_din5008.external_layout_din5008']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/div/t[1]' , '<t t-set="is_din_paperformat" t-value="company.paperformat_id in [env.ref(\'l10n_din5008.paperformat_euro_din_a\', raise_if_not_found=False), env.ref(\'l10n_din5008.paperformat_euro_din\', raise_if_not_found=False)]"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n            <div>'
        values['is_din_paperformat'] = ((values['company'].paperformat_id in [values['env'].ref('l10n_din5008.paperformat_euro_din_a', raise_if_not_found=False), values['env'].ref('l10n_din5008.paperformat_euro_din', raise_if_not_found=False)]))
        # element: '/t/div/t[2]' , '<t t-set="snailmail" t-value="env.context.get(\'snailmail_layout\')"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['snailmail'] = ((values['env'].context.get('snailmail_layout')))
        # element: '/t/div/div[1]' , '<div t-attf-class="header din_page o_company_#{company.id}_layout #{\'din_page_pdf\' if report_type == \'pdf\' and is_din_paperformat else \'\'}"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'header din_page o_company_%s_layout %s' % (self._compile_to_str(((values['company'].id))), self._compile_to_str((('din_page_pdf' if values.get('report_type') == 'pdf' and values.get('is_din_paperformat') else ''))),)
        yield '\n                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div/div[1]/table' , '<table class="company_header table-borderless" t-att-style="\'height: %dmm;\' % (din_header_spacing or 27)"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'company_header table-borderless'
        attrs['style'] = (('height: %dmm;' % (values.get('din_header_spacing') or 27)))
        yield '>\n                    <table'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'table'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div/div[1]/table/tr/td[1]/div' , '<div class="h3 mt0" t-field="company.report_header"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'h3 mt0'
        yield '>\n                        <tr>\n                            <td>'
        field_attrs, content, force_display = self._get_field(((values['company'])), 'report_header', 'company.report_header', 'div', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = field_attrs
        else:
            values['__qweb_attrs__'].update(field_attrs)
        if content is not None and content is not False:
            content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[1]/table/tr/td[1]/div'
                self.env.context['_qweb_error_path_xml'][2] = '<div class="h3 mt0" t-field="company.report_header"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</div>'
        elif force_display:
            yield '<div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '</div>'
        else: values.pop('__qweb_attrs__', None)
        # element: '/t/div/div[1]/table/tr/td[2]/img' , '<img t-if="company.logo" t-att-src="image_data_uri(company.logo)" t-att-style="\'max-height: %dmm;\' % (din_header_spacing or 27)" t-attf-class="#{\'snailmail\' if snailmail else \'\'}"/>'
        yield '</td>\n                            <td>'
        if ((values['company'].logo)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['src'] = ((values['image_data_uri'](values['company'].logo)))
            attrs['style'] = (('max-height: %dmm;' % (values.get('din_header_spacing') or 27)))
            attrs['class'] = '%s' % (self._compile_to_str((('snailmail' if values.get('snailmail') else ''))),)
            yield '<img'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'img'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '/>'
        # element: '/t/div/t[3]' , '<t t-set="layout_background_url" t-value="\'data:image/png;base64,%s\' % company.layout_background_image.decode(\'utf-8\') if company.layout_background_image and company.layout_background == \'Custom\' else                         \'/base/static/img/demo_logo_report.png\' if company.layout_background == \'Demo logo\' else \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '</td>\n                        </tr>\n                    </table>\n                </div>'
        values['layout_background_url'] = (('data:image/png;base64,%s' % values['company'].layout_background_image.decode('utf-8') if values['company'].layout_background_image and values['company'].layout_background == 'Custom' else                         '/base/static/img/demo_logo_report.png' if values['company'].layout_background == 'Demo logo' else ''))
        # element: '/t/div/div[2]' , '<div t-attf-class="din_page invoice_note article o_company_#{company.id}_layout {{\'o_report_layout_background\' if company.layout_background in [\'Geometric\', \'Custom\']  else  \'\'}} #{\'din_page_pdf\' if report_type == \'pdf\' and is_din_paperformat else \'\'} #{\'snailmail\' if snailmail else \'\'}" t-attf-style="{{ \'background-image: url(%s);\' % layout_background_url if layout_background_url else \'\' }}" t-att-data-oe-model="o and o._name" t-att-data-oe-id="o and o.id"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'din_page invoice_note article o_company_%s_layout %s %s %s' % (self._compile_to_str(((values['company'].id))), self._compile_to_str((('o_report_layout_background' if values['company'].layout_background in ['Geometric', 'Custom']  else  ''))), self._compile_to_str((('din_page_pdf' if values.get('report_type') == 'pdf' and values.get('is_din_paperformat') else ''))), self._compile_to_str((('snailmail' if values.get('snailmail') else ''))),)
        attrs['style'] = '%s' % (self._compile_to_str((('background-image: url(%s);' % values.get('layout_background_url') if values.get('layout_background_url') else ''))),)
        attrs['data-oe-model'] = ((values.get('o') and values['o']._name))
        attrs['data-oe-id'] = ((values.get('o') and values['o'].id))
        yield '\n                \n                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div/div[2]/table/tr/td[1]/t' , '<t t-if="o and o._name == \'account.move\' and o.partner_id"/>'
        yield '>\n                    <table class="din_company_info table-borderless">\n                        <tr>\n                            <td>'
        if ((values.get('o') and values['o']._name == 'account.move' and values['o'].partner_id)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/t/t' , '<t t-set="address"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['address'] = QwebContent(self, QwebCallParameters(self.env.context, 'l10n_din5008.external_layout_din5008', 'template_l10n_din5008_external_layout_din5008_t_set_0', values.copy(), 'root', 't-set', (template_options['ref'], '/t/div/div[2]/table/tr/td[1]/t/t', '<t t-set="address"/>')))
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[1]' , '<t t-if="company.name"/>'
        yield '\n                                <div class="address" id="din5008_report_main_address">\n                                    <div class="colored_address">'
        if ((values['company'].name)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[1]/span' , '<span t-field="company.name"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                            '
            field_attrs, content, force_display = self._get_field(((values['company'])), 'name', 'company.name', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[1]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.name"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[2]' , '<t t-if="company.street"/>'
        yield ''
        if ((values['company'].street)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[2]/span[2]' , '<span t-field="company.street"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                            <span>|</span> '
            field_attrs, content, force_display = self._get_field(((values['company'])), 'street', 'company.street', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[2]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.street"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[3]' , '<t t-if="company.street2"/>'
        yield ''
        if ((values['company'].street2)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[3]/span[2]' , '<span t-field="company.street2"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                            <span>|</span> '
            field_attrs, content, force_display = self._get_field(((values['company'])), 'street2', 'company.street2', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[3]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.street2"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[4]' , '<t t-if="company.zip"/>'
        yield ''
        if ((values['company'].zip)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[4]/span[2]' , '<span t-field="company.zip"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                            <span>|</span> '
            field_attrs, content, force_display = self._get_field(((values['company'])), 'zip', 'company.zip', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[4]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.zip"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[5]' , '<t t-if="company.city"/>'
        yield ''
        if ((values['company'].city)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[5]/span[1]' , '<span t-if="not company.zip"/>'
            yield ''
            if ((not values['company'].zip)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                            <span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>|</span>'
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[5]/span[2]' , '<span t-field="company.city"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ' '
            field_attrs, content, force_display = self._get_field(((values['company'])), 'city', 'company.city', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[5]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.city"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[6]' , '<t t-if="company.country_id"/>'
        yield ''
        if ((values['company'].country_id)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/tr/td[1]/div/div/t[6]/span[2]' , '<span t-field="company.country_id.name"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                            <span>|</span> '
            field_attrs, content, force_display = self._get_field(((values['company'].country_id)), 'name', 'company.country_id.name', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/div/t[6]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.country_id.name"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield ''
        # element: '/t/div/div[2]/table/tr/td[1]/div/span[1]' , '<span t-if="address and not snailmail"/>'
        yield '\n                                    </div>\n                                    <hr class="company_invoice_line"/>'
        if ((values.get('address') and not values.get('snailmail'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                    <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/table/tr/td[1]/div/span[1]/t' , '<t t-out="address"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                                        '
            content = ((values.get('address')))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/span[1]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="address"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '\n                                    </span>'
        # element: '/t/div/div[2]/table/tr/td[1]/div/span[2]' , '<span t-if="din5008_document_information and snailmail"/>'
        yield ''
        if ((values.get('din5008_document_information') and values.get('snailmail'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                    <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/table/tr/td[1]/div/span[2]/span/t' , '<t t-out="din5008_document_information"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                                        <span>\n                                            '
            content = ((values.get('din5008_document_information')))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/span[2]/span/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="din5008_document_information"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '\n                                        </span>\n                                    </span>'
        else:
            # element: '/t/div/div[2]/table/tr/td[1]/div/span[3]' , '<span t-else="fallback_address" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                    <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/table/tr/td[1]/div/span[3]/t' , '<t t-out="fallback_address" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
            values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                                        '
            content = ((values.get('fallback_address')))
            widget_attrs, content, force_display = self._get_widget(content, 'fallback_address', 't', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
            content = self._compile_to_str(content)
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[1]/div/span[3]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="fallback_address" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
                    yield content
                else:
                    yield str(escape(content))
            else: values.pop('__qweb_attrs__', None)
            yield '\n                                    </span>'
        # element: '/t/div/div[2]/table/tr/td[2]' , '<td t-if="din5008_document_information and not snailmail"/>'
        yield '\n                                </div>\n                            </td>'
        if ((values.get('din5008_document_information') and not values.get('snailmail'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <td'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'td'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/table/tr/td[2]/t' , '<t t-out="din5008_document_information"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                                '
            content = ((values.get('din5008_document_information')))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="din5008_document_information"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '\n                            </td>'
        # element: '/t/div/div[2]/table/tr/td[3]' , '<td t-if="snailmail"/>'
        yield ''
        if ((values.get('snailmail'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <td'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'td'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/table/tr/td[3]/div/t' , '<t t-set="recipient_partner" t-value="o.partner_shipping_id or o.partner_id"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                                <div class="snailmail_recipient_address_area">'
            values['recipient_partner'] = ((values['o'].partner_shipping_id or values['o'].partner_id))
            # element: '/t/div/div[2]/table/tr/td[3]/div/address' , '<address t-out="recipient_partner" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
            values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                    '
            content = ((values.get('recipient_partner')))
            widget_attrs, content, force_display = self._get_widget(content, 'recipient_partner', 'address', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
            content = self._compile_to_str(content)
            if content is not None and content is not False:
                yield '<address'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'address'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/tr/td[3]/div/address'
                    self.env.context['_qweb_error_path_xml'][2] = '<address t-out="recipient_partner" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</address>'
            elif force_display:
                yield '<address'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'address'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</address>'
            else: values.pop('__qweb_attrs__', None)
            yield '\n                                </div>\n                            </td>'
        # element: '/t/div/div[2]/table/t' , '<t t-if="din5008_address_block"/>'
        yield '\n                        </tr>'
        if ((values.get('din5008_address_block'))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/div/div[2]/table/t/t' , '<t t-out="din5008_address_block"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            '
            content = ((values.get('din5008_address_block')))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/table/t/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="din5008_address_block"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield ''
        # element: '/t/div/div[2]/h2/span[1]' , '<span t-if="not o and not docs"/>'
        yield '\n                    </table>\n                    <h2>'
        if ((not values.get('o') and not values.get('docs'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield template_text('l10n_din5008.external_layout_din5008', lang, '>Invoice</span>')
        else:
            # element: '/t/div/div[2]/h2/span[2]' , '<span t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[2]/h2/span[2]/t[1]' , '<t t-set="o" t-value="docs[0]" t-if="not o"/>'
            yield '>'
            if ((not values.get('o'))):
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['o'] = ((values['docs'][0]))
            # element: '/t/div/div[2]/h2/span[2]/t[2]' , '<t t-if="din5008_document_title"/>'
            yield ''
            if ((values.get('din5008_document_title'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div/div[2]/h2/span[2]/t[2]/t' , '<t t-out="din5008_document_title"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                '
                content = ((values.get('din5008_document_title')))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/h2/span[2]/t[2]/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="din5008_document_title"/>'
                        yield content
                    else:
                        yield str(escape(content))
                yield ''
            else:
                # element: '/t/div/div[2]/h2/span[2]/span' , '<span t-elif="\'name\' in o" t-field="o.name" t-else-valid="True"/>'
                if (('name' in values.get('o'))):
                    attrs = values['__qweb_attrs__'] = {}
                    field_attrs, content, force_display = self._get_field(((values['o'])), 'name', 'o.name', 'span', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = field_attrs
                    else:
                        values['__qweb_attrs__'].update(field_attrs)
                    if content is not None and content is not False:
                        content = self._compile_to_str(content)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[2]/h2/span[2]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-elif="\'name\' in o" t-field="o.name" t-else-valid="True"/>'
                            yield content
                        else:
                            yield str(escape(content))
                        yield '</span>'
                    elif force_display:
                        yield '<span'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'span'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        yield '>'
                        yield '</span>'
                    else: values.pop('__qweb_attrs__', None)
            yield '\n                        </span>'
        # element: '/t/div/div[2]/t' , '<t t-out="0"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                    </h2>\n                    '
        if True:
            yield values.get(0, '')
        # element: '/t/div/div[3]' , '<div t-attf-class="din_page footer o_company_#{company.id}_layout #{\'din_page_pdf\' if report_type == \'pdf\' and is_din_paperformat else \'\'}"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'din_page footer o_company_%s_layout %s' % (self._compile_to_str(((values['company'].id))), self._compile_to_str((('din_page_pdf' if values.get('report_type') == 'pdf' and values.get('is_din_paperformat') else ''))),)
        yield '\n                </div>\n\n                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div/div[3]/div[2]/table/tr/td[1]/ul/li' , '<li t-if="company.company_details"/>'
        yield template_text('l10n_din5008.external_layout_din5008', lang, '>\n                    <div class="text-end page_number">\n                        <div class="text-muted">\n                            Page: <span class="page"></span> of <span class="topage"></span>\n                        </div>\n                    </div>\n                    <div class="company_details">\n                        <table class="table-borderless">\n                            <tr>\n                                <td colspan="3">\n                                    <ul class="list-inline">')
        if ((values['company'].company_details)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[3]/div[2]/table/tr/td[1]/ul/li/span' , '<span t-field="company.company_details"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            field_attrs, content, force_display = self._get_field(((values['company'])), 'company_details', 'company.company_details', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[1]/ul/li/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.company_details"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield '</li>'
        # element: '/t/div/div[3]/div[2]/table/tr/td[2]/ul/li' , '<li t-if="company.report_footer"/>'
        yield '\n                                    </ul>\n                                </td>\n                                <td colspan="4">\n                                    <ul class="list-inline">'
        if ((values['company'].report_footer)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[3]/div[2]/table/tr/td[2]/ul/li/span' , '<span t-field="company.report_footer"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            field_attrs, content, force_display = self._get_field(((values['company'])), 'report_footer', 'company.report_footer', 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = field_attrs
            else:
                values['__qweb_attrs__'].update(field_attrs)
            if content is not None and content is not False:
                content = self._compile_to_str(content)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[2]/ul/li/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.report_footer"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            elif force_display:
                yield '<span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield '</span>'
            else: values.pop('__qweb_attrs__', None)
            yield '</li>'
        # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/t' , '<t t-set="default_vat_label"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                    </ul>\n                                </td>\n                                <td colspan="2">\n                                    <ul class="list-inline">'
        values['default_vat_label'] = QwebContent(self, QwebCallParameters(self.env.context, 'l10n_din5008.external_layout_din5008', 'template_l10n_din5008_external_layout_din5008_t_set_1', values.copy(), 'root', 't-set', (template_options['ref'], '/t/div/div[3]/div[2]/table/tr/td[3]/ul/t', '<t t-set="default_vat_label"/>')))
        # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]' , '<li t-if="company.vat"/>'
        yield ''
        if ((values['company'].vat)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/t' , '<t t-out="company.account_fiscal_country_id.vat_label or default_vat_label"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            content = ((values['company'].account_fiscal_country_id.vat_label or values.get('default_vat_label')))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="company.account_fiscal_country_id.vat_label or default_vat_label"/>'
                    yield content
                else:
                    yield str(escape(content))
            # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/span[1]' , '<span t-if="forced_vat" t-out="forced_vat"/>'
            yield ':'
            if ((values.get('forced_vat'))):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                            '
                content = ((values.get('forced_vat')))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/span[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-if="forced_vat" t-out="forced_vat"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
            else:
                # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/span[2]' , '<span t-else="" t-field="company.vat" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                            '
                field_attrs, content, force_display = self._get_field(((values['company'])), 'vat', 'company.vat', 'span', values.pop('__qweb_options__', {}), values)
                if values.get('__qweb_attrs__') is None:
                    values['__qweb_attrs__'] = field_attrs
                else:
                    values['__qweb_attrs__'].update(field_attrs)
                if content is not None and content is not False:
                    content = self._compile_to_str(content)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[1]/span[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-else="" t-field="company.vat" t-else-valid="True"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                elif force_display:
                    yield '<span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    yield '</span>'
                else: values.pop('__qweb_attrs__', None)
            yield '\n                                        </li>'
        # element: '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[2]/span' , '<span t-field="company.company_registry"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                        <li>'
        field_attrs, content, force_display = self._get_field(((values['company'])), 'company_registry', 'company.company_registry', 'span', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = field_attrs
        else:
            values['__qweb_attrs__'].update(field_attrs)
        if content is not None and content is not False:
            content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[3]/ul/li[2]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.company_registry"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</span>'
        elif force_display:
            yield '<span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '</span>'
        else: values.pop('__qweb_attrs__', None)
        # element: '/t/div/div[3]/div[2]/table/tr/td[4]' , '<td colspan="3" t-if="company.partner_id.bank_ids"/>'
        yield '</li>\n                                    </ul>\n                                </td>'
        if ((values['company'].partner_id.bank_ids)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['colspan'] = '3'
            yield '\n                                <td'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'td'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t' , '<t t-foreach="company.partner_id.bank_ids[:2]" t-as="bank"/>'
            yield '>\n                                    <ul class="list-inline">'
            template_l10n_din5008_external_layout_din5008_t_foreach_2 = ((values['company'].partner_id.bank_ids[:2])) or []
            if isinstance(template_l10n_din5008_external_layout_din5008_t_foreach_2, Sized):
                values['bank_size'] = template_l10n_din5008_external_layout_din5008_size_3 = len(template_l10n_din5008_external_layout_din5008_t_foreach_2)
            elif (template_l10n_din5008_external_layout_din5008_t_foreach_2).__class__ == int:
                values['bank_size'] = template_l10n_din5008_external_layout_din5008_size_3 = template_l10n_din5008_external_layout_din5008_t_foreach_2
                template_l10n_din5008_external_layout_din5008_t_foreach_2 = range(template_l10n_din5008_external_layout_din5008_size_3)
            else:
                template_l10n_din5008_external_layout_din5008_size_3 = None
            template_l10n_din5008_external_layout_din5008_has_value_4 = False
            if isinstance(template_l10n_din5008_external_layout_din5008_t_foreach_2, Mapping):
                template_l10n_din5008_external_layout_din5008_t_foreach_2 = template_l10n_din5008_external_layout_din5008_t_foreach_2.items()
                template_l10n_din5008_external_layout_din5008_has_value_4 = True
            for index, item in enumerate(template_l10n_din5008_external_layout_din5008_t_foreach_2):
                values['bank_index'] = index
                if template_l10n_din5008_external_layout_din5008_has_value_4:
                    values['bank'], values['bank_value'] = item
                else:
                    values['bank'] = values['bank_value'] = item
                values['bank_first'] = values['bank_index'] == 0
                if template_l10n_din5008_external_layout_din5008_size_3 is not None:
                    values['bank_last'] = index + 1 == template_l10n_din5008_external_layout_din5008_size_3
                values['bank_odd'] = index % 2
                values['bank_even'] = not values['bank_odd']
                values['bank_parity'] = 'odd' if values['bank_odd'] else 'even'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[1]/span' , '<span t-field="bank.bank_id.name"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                            <li>'
                field_attrs, content, force_display = self._get_field(((values['bank'].bank_id)), 'name', 'bank.bank_id.name', 'span', values.pop('__qweb_options__', {}), values)
                if values.get('__qweb_attrs__') is None:
                    values['__qweb_attrs__'] = field_attrs
                else:
                    values['__qweb_attrs__'].update(field_attrs)
                if content is not None and content is not False:
                    content = self._compile_to_str(content)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="bank.bank_id.name"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                elif force_display:
                    yield '<span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    yield '</span>'
                else: values.pop('__qweb_attrs__', None)
                # element: '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[2]/span' , '<span t-field="bank.acc_number"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('l10n_din5008.external_layout_din5008', lang, '</li>\n                                            <li class="text-nowrap">IBAN: ')
                field_attrs, content, force_display = self._get_field(((values['bank'])), 'acc_number', 'bank.acc_number', 'span', values.pop('__qweb_options__', {}), values)
                if values.get('__qweb_attrs__') is None:
                    values['__qweb_attrs__'] = field_attrs
                else:
                    values['__qweb_attrs__'].update(field_attrs)
                if content is not None and content is not False:
                    content = self._compile_to_str(content)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="bank.acc_number"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                elif force_display:
                    yield '<span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    yield '</span>'
                else: values.pop('__qweb_attrs__', None)
                # element: '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[3]/span' , '<span t-field="bank.bank_id.bic"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('l10n_din5008.external_layout_din5008', lang, '</li>\n                                            <li>BIC: ')
                field_attrs, content, force_display = self._get_field(((values['bank'].bank_id)), 'bic', 'bank.bank_id.bic', 'span', values.pop('__qweb_options__', {}), values)
                if values.get('__qweb_attrs__') is None:
                    values['__qweb_attrs__'] = field_attrs
                else:
                    values['__qweb_attrs__'].update(field_attrs)
                if content is not None and content is not False:
                    content = self._compile_to_str(content)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/div[3]/div[2]/table/tr/td[4]/ul/t/li[3]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="bank.bank_id.bic"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                elif force_display:
                    yield '<span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    yield '</span>'
                else: values.pop('__qweb_attrs__', None)
                yield '</li>'
            yield '\n                                    </ul>\n                                </td>'
        yield '\n                            </tr>\n                        </table>\n                    </div>\n                </div>\n            </div>'
def template_l10n_din5008_external_layout_din5008(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'l10n_din5008.external_layout_din5008'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['l10n_din5008.external_layout_din5008'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['l10n_din5008.external_layout_din5008'] = code
    yield from template_l10n_din5008_external_layout_din5008_content(self, values)
template_functions = {
    'template_l10n_din5008_external_layout_din5008_t_set_0': template_l10n_din5008_external_layout_din5008_t_set_0,
    'template_l10n_din5008_external_layout_din5008_t_set_1': template_l10n_din5008_external_layout_din5008_t_set_1,
    'template_l10n_din5008_external_layout_din5008_content': template_l10n_din5008_external_layout_din5008_content,
    'template_l10n_din5008_external_layout_din5008': template_l10n_din5008_external_layout_din5008,
}
