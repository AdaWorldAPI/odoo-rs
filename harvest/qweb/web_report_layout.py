# web.report_layout, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
from collections.abc import Mapping, Sized

from markupsafe import Markup, escape

from odoo.addons.base.models.ir_qweb import VOID_ELEMENTS, QwebCallParameters, QwebContent

template_options = {   'edit_translations': False,
    'inherit_branding': False,
    'inherit_branding_auto': False,
    'lang': 'en_US',
    'profile': False,
    'raise_on_forbidden_code_for_model': False,
    'ref': 'web.report_layout',
    'ref_name': 'web.report_layout',
    'snippet_lang': False}
code = None
def template_web_report_layout_content(self, values):
        # element: '/t' , '<t name="Report layout"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'Report layout'
        # element: '/t/html' , '<html t-att-lang="lang and lang.replace(\'_\', \'-\')" t-att-data-report-margin-top="data_report_margin_top" t-att-data-report-header-spacing="data_report_header_spacing" t-att-data-report-dpi="data_report_dpi" t-att-data-report-landscape="data_report_landscape" t-att-web-base-url="web_base_url"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['lang'] = ((values.get('lang') and values['lang'].replace('_', '-')))
        attrs['data-report-margin-top'] = ((values.get('data_report_margin_top')))
        attrs['data-report-header-spacing'] = ((values.get('data_report_header_spacing')))
        attrs['data-report-dpi'] = ((values.get('data_report_dpi')))
        attrs['data-report-landscape'] = ((values.get('data_report_landscape')))
        attrs['web-base-url'] = ((values.get('web_base_url')))
        yield '<!DOCTYPE html>\n        <html'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'html'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/html/head/title/t' , '<t t-esc="title or \'Odoo Report\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n            <head>\n                <meta charset="utf-8"/>\n                <meta name="viewport" content="initial-scale=1"/>\n                <title>'
        content = ((values.get('title') or 'Odoo Report'))
        if content is not None and content is not False:
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/html/head/title/t'
                self.env.context['_qweb_error_path_xml'][2] = '<t t-esc="title or \'Odoo Report\'"/>'
                yield content
            else:
                yield str(escape(content))
        # element: '/t/html/head/t[1]' , '<t t-call-assets="web.report_assets_common" t-autoprefix="true"/>'
        yield '</title>\n                '
        t_call_assets_nodes = self._get_asset_nodes(
                        'web.report_assets_common',
                        css=True,
                        js=True,
                        debug=values.get("debug"),
                        defer_load=False,
                        lazy_load=False,
                        media=False,
                        autoprefix=True
                    )
        for index, (tagName, asset_attrs) in enumerate(t_call_assets_nodes):
            if index:
                yield '\n        '
            yield '<'
            yield tagName

            attrs = self._post_processing_att(tagName, asset_attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'

            if tagName in VOID_ELEMENTS:
                yield '/>'
            else:
                yield '>'
                yield '</'
                yield tagName
                yield '>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/html/head/t[2]' , '<t t-if="env and env.context.get(\'snailmail_layout\')" t-call-assets="snailmail.report_assets_snailmail" t-autoprefix="true"/>'
        yield '\n                \n                \n                <script type="text/javascript">\n                    document.addEventListener(\'DOMContentLoaded\', () => {\n                        if (window.self !== window.top) {\n                            document.body.classList.add("o_in_iframe", "container-fluid");\n                            document.body.classList.remove("container");\n                        }\n                    });\n                </script>'
        if ((values.get('env') and values['env'].context.get('snailmail_layout'))):
            yield '\n            '
            t_call_assets_nodes = self._get_asset_nodes(
                            'snailmail.report_assets_snailmail',
                            css=True,
                            js=True,
                            debug=values.get("debug"),
                            defer_load=False,
                            lazy_load=False,
                            media=False,
                            autoprefix=True
                        )
            for index, (tagName, asset_attrs) in enumerate(t_call_assets_nodes):
                if index:
                    yield '\n        '
                yield '<'
                yield tagName

                attrs = self._post_processing_att(tagName, asset_attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'

                if tagName in VOID_ELEMENTS:
                    yield '/>'
                else:
                    yield '>'
                    yield '</'
                    yield tagName
                    yield '>'
            attrs = values['__qweb_attrs__'] = {}
        # element: '/t/html/body' , '<body t-attf-class="o_body_html {{\'container\' if not full_width else \'container-fluid\'}} overflow-x-hidden" t-att-dir="env[\'res.lang\']._get_data(code=lang or env.user.lang).direction or \'ltr\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'o_body_html %s overflow-x-hidden' % (self._compile_to_str((('container' if not values.get('full_width') else 'container-fluid'))),)
        attrs['dir'] = ((values['env']['res.lang']._get_data(code=values.get('lang') or values['env'].user.lang).direction or 'ltr'))
        yield '\n            </head>\n            <body'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'body'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/html/body/div/main/t' , '<t t-out="0"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n                <div id="wrapwrap">\n                    <main>\n                        '
        if True:
            yield values.get(0, '')
        yield '\n                    </main>\n                </div>\n            </body>\n        </html>'
def template_web_report_layout(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'web.report_layout'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['web.report_layout'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['web.report_layout'] = code
    yield from template_web_report_layout_content(self, values)
template_functions = {
    'template_web_report_layout_content': template_web_report_layout_content,
    'template_web_report_layout': template_web_report_layout,
}
