# base.contact_name, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'base.contact_name',
    'ref_name': 'base.contact_name',
    'snippet_lang': False}
code = None
def template_base_contact_name_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/div' , '<div t-if="\'name\' in fields"/>'
        yield ''
        if (('name' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n    <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div/t[1]' , '<t t-if="object.name"/>'
            yield '>'
            if ((values['object'].name)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div/t[1]/span' , '<span itemprop="name" t-esc="name"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['itemprop'] = 'name'
                yield '\n            '
                content = ((values.get('name')))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="name" t-esc="name"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                yield ''
            # element: '/t/div/t[2]' , '<t t-if="not object.name and object.parent_name"/>'
            yield ''
            if ((not values['object'].name and values['object'].parent_name)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div/t[2]/span' , '<span itemprop="name" t-esc="object.parent_name"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['itemprop'] = 'name'
                yield '\n            '
                content = ((values['object'].parent_name))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="name" t-esc="object.parent_name"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                yield ''
            # element: '/t/div/t[3]' , '<t t-if="options.get(\'country_image\') and \'country_id\' in fields and object.country_id and object.country_id.image_url"/>'
            yield ''
            if ((values['options'].get('country_image') and 'country_id' in values.get('fields') and values['object'].country_id and values['object'].country_id.image_url)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div/t[3]/span' , '<span t-field="object.country_id.image_url" t-options="{&quot;widget&quot;: &quot;image_url&quot;, &quot;class&quot;: &quot;country_flag&quot;}"/>'
                values['__qweb_options__'] = (({"widget": "image_url", "class": "country_flag"}))
                attrs = values['__qweb_attrs__'] = {}
                yield '\n            '
                field_attrs, content, force_display = self._get_field(((values['object'].country_id)), 'image_url', 'object.country_id.image_url', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div/t[3]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="object.country_id.image_url" t-options="{&quot;widget&quot;: &quot;image_url&quot;, &quot;class&quot;: &quot;country_flag&quot;}"/>'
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
            yield '\n    </div>'
        yield ''
def template_base_contact_name(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'base.contact_name'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['base.contact_name'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['base.contact_name'] = code
    yield from template_base_contact_name_content(self, values)
template_functions = {
    'template_base_contact_name_content': template_base_contact_name_content,
    'template_base_contact_name': template_base_contact_name,
}
