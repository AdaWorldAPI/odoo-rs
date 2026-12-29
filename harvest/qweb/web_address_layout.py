# web.address_layout, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'web.address_layout',
    'ref_name': 'web.address_layout',
    'snippet_lang': False}
code = None
def template_web_address_layout_t_set_0(self, values):
    lang = self.env.context['__qweb_loaded_options']['web.address_layout']['lang']
    # element: '/t/div[1]/t[1]/t[2]' , '<t t-set="information_block_content"/>'
    # element: '/t/div[1]/t[1]/t[2]/div' , '<div name="information_block" t-att-class="\'col-6\' + (\' offset-1\' if custom_layout_address else \'\')"/>'
    attrs = values['__qweb_attrs__'] = {}
    attrs['name'] = 'information_block'
    attrs['class'] = (('col-6' + (' offset-1' if values.get('custom_layout_address') else '')))
    yield '\n                    <div'
    attrs = values.pop('__qweb_attrs__', None)
    if attrs:
        tagName = 'div'
        attrs = self._post_processing_att(tagName, attrs)
        for name, value in attrs.items():
            if value or isinstance(value, str):
                yield f' {escape(str(name))}="{escape(str(value))}"'
    # element: '/t/div[1]/t[1]/t[2]/div/t' , '<t t-out="information_block or None"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '>\n                        '
    content = ((values.get('information_block') or None))
    if content is not None and content is not False:
        if isinstance(content, QwebContent):
            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
            self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/t[1]/t[2]/div/t'
            self.env.context['_qweb_error_path_xml'][2] = '<t t-out="information_block or None"/>'
            yield content
        else:
            yield str(escape(content))
    else:
        yield template_text('web.address_layout', lang, '\n                            <div class="bg-light border-1 rounded h-100 d-flex flex-column align-items-center justify-content-center p-4 opacity-75 text-muted text-center">\n                                <strong>Information block</strong>\n                                <div>Usually contains a source address or a complementary address.</div>\n                            </div>\n                        ')
    yield '\n                    </div>\n                '
def template_web_address_layout_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['web.address_layout']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t' , '<t t-set="colclass" t-value="(\'col-sm-5\' if report_type == \'html\' else \'col-5\') + \' ms-auto\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['colclass'] = ((('col-sm-5' if values.get('report_type') == 'html' else 'col-5') + ' ms-auto'))
        # element: '/t/div[1]' , '<div t-if="address" t-attf-class="address row mb-4" title="This block is not always present depending on the printed document."/>'
        yield ''
        if ((values.get('address'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['title'] = template_text('web.address_layout', lang, 'This block is not always present depending on the printed document.')
            attrs['class'] = 'address row mb-4'
            yield '\n        <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/t[1]' , '<t t-if="information_block"/>'
            yield '>'
            if ((values.get('information_block'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/div[1]/t[1]/t[1]' , '<t t-set="colclass" t-value="\'col-5\' + (\'\' if custom_layout_address else \' offset-1\')"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['colclass'] = (('col-5' + ('' if values.get('custom_layout_address') else ' offset-1')))
                # element: '/t/div[1]/t[1]/t[2]' , '<t t-set="information_block_content"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['information_block_content'] = QwebContent(self, QwebCallParameters(self.env.context, 'web.address_layout', 'template_web_address_layout_t_set_0', values.copy(), 'root', 't-set', (template_options['ref'], '/t/div[1]/t[1]/t[2]', '<t t-set="information_block_content"/>')))
                yield ''
            # element: '/t/div[1]/t[2]' , '<t t-if="not custom_layout_address" t-out="information_block_content"/>'
            yield '\n'
            if ((not values.get('custom_layout_address'))):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n            '
                content = ((values.get('information_block_content')))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/t[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-if="not custom_layout_address" t-out="information_block_content"/>'
                        yield content
                    else:
                        yield str(escape(content))
            # element: '/t/div[1]/div' , '<div name="address" t-att-class="not custom_layout_address and colclass or information_block and colclass"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['name'] = 'address'
            attrs['class'] = ((not values.get('custom_layout_address') and values.get('colclass') or values.get('information_block') and values.get('colclass')))
            yield '\n\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/div[1]/div/t' , '<t t-esc="address or None"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>\n                '
            content = ((values.get('address') or None))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/div/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="address or None"/>'
                    yield content
                else:
                    yield str(escape(content))
            else:
                yield template_text('web.address_layout', lang, '\n                    <div class="bg-light border-1 rounded h-100 d-flex flex-column align-items-center justify-content-center p-4 opacity-75 text-muted text-center">\n                        <strong>Address block</strong>\n                        <div>Usually contains the address of the document\'s recipient.</div>\n                    </div>\n                ')
            # element: '/t/div[1]/t[3]' , '<t t-if="custom_layout_address" t-out="information_block_content"/>'
            yield '\n            </div>\n'
            if ((values.get('custom_layout_address'))):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n            '
                content = ((values.get('information_block_content')))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/div[1]/t[3]'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-if="custom_layout_address" t-out="information_block_content"/>'
                        yield content
                    else:
                        yield str(escape(content))
            yield '\n        </div>'
        else:
            # element: '/t/div[2]' , '<div class="oe_structure" t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'oe_structure'
            yield '\n        <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '></div>'
        yield ''
def template_web_address_layout(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'web.address_layout'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['web.address_layout'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['web.address_layout'] = code
    yield from template_web_address_layout_content(self, values)
template_functions = {
    'template_web_address_layout_t_set_0': template_web_address_layout_t_set_0,
    'template_web_address_layout_content': template_web_address_layout_content,
    'template_web_address_layout': template_web_address_layout,
}
