# web.external_layout_standard, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'web.external_layout_standard',
    'ref_name': 'web.external_layout_standard',
    'snippet_lang': False}
code = None
def template_web_external_layout_standard_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['web.external_layout_standard']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/div[1]' , '<div t-attf-class="header o_company_#{company.id}_layout"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'header o_company_%s_layout' % (self._compile_to_str(((values['company'].id))),)
        yield '\n        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div[1]/div[1]/img' , '<img t-if="company.logo" class="o_company_logo_small" t-att-src="image_data_uri(company.logo)" alt="Logo"/>'
        yield '>\n            <div class="d-flex justify-content-between align-items-center mb-2">'
        if ((values['company'].logo)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'o_company_logo_small'
            attrs['alt'] = template_text('web.external_layout_standard', lang, 'Logo')
            attrs['src'] = ((values['image_data_uri'](values['company'].logo)))
            yield '\n                <img'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'img'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '/>'
        # element: '/t/div[1]/div[1]/div' , '<div t-if="company.report_header" t-field="company.report_header" class="o_company_tagline mw-50 fw-bold"/>'
        yield ''
        if ((values['company'].report_header)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'o_company_tagline mw-50 fw-bold'
            yield '\n                '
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[1]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-if="company.report_header" t-field="company.report_header" class="o_company_tagline mw-50 fw-bold"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</div>'
            else:
                yield '<div'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'div'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield template_text('web.external_layout_standard', lang, 'Company tagline')
                yield '</div>'
        # element: '/t/div[1]/div[2]/div/ul/li[1]' , '<li t-if="company.is_company_details_empty"/>'
        yield '\n            </div>\n            <div class="row">\n                <div class="col-6" name="company_address">\n                    <ul class="list-unstyled" name="company_address_list">'
        if ((values['company'].is_company_details_empty)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/div[2]/div/ul/li[1]/span' , '<span t-field="company.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: true}"/>'
            values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": values.get('true')}))
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            field_attrs, content, force_display = self._get_field(((values['company'])), 'partner_id', 'company.partner_id', 'span', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[1]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: true}"/>'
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
                yield template_text('web.external_layout_standard', lang, '\n                            <div class="bg-light border-1 rounded h-100 d-flex flex-column align-items-center justify-content-center p-4 w-100 opacity-75 text-muted text-center">\n                                <strong>Company address block</strong>\n                                <div>Contains the company address.</div>\n                            </div>\n                        ')
                yield '</span>'
            yield '</li>'
        else:
            # element: '/t/div[1]/div[2]/div/ul/li[2]' , '<li t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/div[2]/div/ul/li[2]/span' , '<span t-field="company.company_details"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                            '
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[2]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="company.company_details"/>'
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
                yield template_text('web.external_layout_standard', lang, '\n                                <div class="bg-light border-1 rounded h-100 d-flex flex-column align-items-center justify-content-center p-4 w-100 opacity-75 text-muted text-center">\n                                    <strong>Company details block</strong>\n                                    <div>Contains the company details.</div>\n                                </div>\n                            ')
                yield '</span>'
            yield '\n                        </li>'
        # element: '/t/div[1]/div[2]/div/ul/li[3]' , '<li t-if="not forced_vat"/>'
        yield ''
        if ((not values.get('forced_vat'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/div[2]/div/ul/li[3]/t' , '<t t-if="company.vat"/>'
            yield '>'
            if ((values['company'].vat)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div[1]/div[2]/div/ul/li[3]/t/t' , '<t t-esc="company.country_id.vat_label or \'Tax ID\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                '
                content = ((values['company'].country_id.vat_label or 'Tax ID'))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[3]/t/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="company.country_id.vat_label or \'Tax ID\'"/>'
                        yield content
                    else:
                        yield str(escape(content))
                else:
                    yield template_text('web.external_layout_standard', lang, 'Tax ID')
                # element: '/t/div[1]/div[2]/div/ul/li[3]/t/span' , '<span t-esc="company.vat"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ':\n                                '
                content = ((values['company'].vat))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[3]/t/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-esc="company.vat"/>'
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
                    yield template_text('web.external_layout_standard', lang, 'US12345671')
                    yield '</span>'
                yield ''
            yield '\n                        </li>'
        else:
            # element: '/t/div[1]/div[2]/div/ul/li[4]' , '<li t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/div[2]/div/ul/li[4]/t' , '<t t-esc="company.country_id.vat_label or \'Tax ID\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                            '
            content = ((values['company'].country_id.vat_label or 'Tax ID'))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[4]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="company.country_id.vat_label or \'Tax ID\'"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield template_text('web.external_layout_standard', lang, 'Tax ID')
            # element: '/t/div[1]/div[2]/div/ul/li[4]/span' , '<span t-esc="forced_vat"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ':\n                            '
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div[2]/div/ul/li[4]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-esc="forced_vat"/>'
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
                yield template_text('web.external_layout_standard', lang, 'US12345671')
                yield '</span>'
            yield '\n                        </li>'
        # element: '/t/t' , '<t t-set="layout_background_url" t-value="\'data:image/png;base64,%s\' % company.layout_background_image.decode(\'utf-8\') if company.layout_background_image and company.layout_background == \'Custom\' else                 \'/base/static/img/demo_logo_report.png\' if company.layout_background == \'Demo logo\' else \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                    </ul>\n                </div>\n            </div>\n        </div>'
        values['layout_background_url'] = (('data:image/png;base64,%s' % values['company'].layout_background_image.decode('utf-8') if values['company'].layout_background_image and values['company'].layout_background == 'Custom' else                 '/base/static/img/demo_logo_report.png' if values['company'].layout_background == 'Demo logo' else ''))
        # element: '/t/div[2]' , '<div t-attf-class="article o_report_layout_standard o_table_standard o_company_#{company.id}_layout o_snail_mail {{\'o_report_layout_background\' if company.layout_background != \'Blank\' else \'\'}}" t-attf-style="{{ \'background-image: url(%s);\' % layout_background_url if layout_background_url else \'\' }}" t-att-data-oe-model="o and o._name" t-att-data-oe-id="o and o.id" t-att-data-oe-lang="o and o.env.context.get(\'lang\')"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'article o_report_layout_standard o_table_standard o_company_%s_layout o_snail_mail %s' % (self._compile_to_str(((values['company'].id))), self._compile_to_str((('o_report_layout_background' if values['company'].layout_background != 'Blank' else ''))),)
        attrs['style'] = '%s' % (self._compile_to_str((('background-image: url(%s);' % values.get('layout_background_url') if values.get('layout_background_url') else ''))),)
        attrs['data-oe-model'] = ((values.get('o') and values['o']._name))
        attrs['data-oe-id'] = ((values.get('o') and values['o'].id))
        attrs['data-oe-lang'] = ((values.get('o') and values['o'].env.context.get('lang')))
        yield '\n        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div[2]/t[1]' , '<t t-call="web.address_layout"/>'
        yield '>'
        t_call_options = values.pop('__qweb_options__', {})
        t_call_values = { 0: '' }
        template = 'web.address_layout'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/div[2]/t[1]', '<t t-call="web.address_layout"/>'))
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/div[2]/h2' , '<h2 t-out="layout_document_title"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n            '
        content = ((values.get('layout_document_title')))
        if content is not None and content is not False:
            yield '<h2'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'h2'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/div[2]/h2'
                self.env.context['_qweb_error_path_xml'][2] = '<h2 t-out="layout_document_title"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</h2>'
        # element: '/t/div[2]/t[2]' , '<t t-out="0"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n            '
        if True:
            yield values.get(0, '')
        # element: '/t/div[3]' , '<div t-attf-class="footer o_company_#{company.id}_layout {{report_type != \'pdf\' and \'mt-auto\'}}"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'footer o_company_%s_layout %s' % (self._compile_to_str(((values['company'].id))), self._compile_to_str(((values.get('report_type') != 'pdf' and 'mt-auto'))),)
        yield '\n        </div>\n\n        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/div[3]/div/div[1]' , '<div class="flex-grow-1 text-start me-2" t-field="company.report_footer"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'flex-grow-1 text-start me-2'
        yield '>\n            <div class="o_footer_content d-flex border-top pt-2">\n                '
        field_attrs, content, force_display = self._get_field(((values['company'])), 'report_footer', 'company.report_footer', 'div', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/div[3]/div/div[1]'
                self.env.context['_qweb_error_path_xml'][2] = '<div class="flex-grow-1 text-start me-2" t-field="company.report_footer"/>'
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
        # element: '/t/div[3]/div/div[2]/div[1]' , '<div t-if="report_type == \'pdf\' and display_name_in_footer" t-out="o.name"/>'
        yield '\n                <div class="text-end text-muted">'
        if ((values.get('report_type') == 'pdf' and values.get('display_name_in_footer'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                    '
            content = ((values['o'].name))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[3]/div/div[2]/div[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-if="report_type == \'pdf\' and display_name_in_footer" t-out="o.name"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</div>'
            else:
                yield '<div'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'div'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '>'
                yield template_text('web.external_layout_standard', lang, '(document name)')
                yield '</div>'
        # element: '/t/div[3]/div/div[2]/div[2]' , '<div t-if="report_type == \'pdf\'" class="text-nowrap"/>'
        yield ''
        if ((values.get('report_type') == 'pdf')):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'text-nowrap'
            yield '\n                    <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield template_text('web.external_layout_standard', lang, '>Page <span class="page"></span> / <span class="topage"></span></div>')
        yield '\n                </div>\n            </div>\n        </div>'
def template_web_external_layout_standard(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'web.external_layout_standard'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['web.external_layout_standard'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['web.external_layout_standard'] = code
    yield from template_web_external_layout_standard_content(self, values)
template_functions = {
    'template_web_external_layout_standard_content': template_web_external_layout_standard_content,
    'template_web_external_layout_standard': template_web_external_layout_standard,
}
