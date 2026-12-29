# account.document_tax_totals, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'account.document_tax_totals',
    'ref_name': 'account.document_tax_totals',
    'snippet_lang': False}
code = None
def template_account_document_tax_totals_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['account.document_tax_totals']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t[1]' , '<t t-set="same_tax_base" t-value="tax_totals[\'same_tax_base\']"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n            '
        values['same_tax_base'] = ((values['tax_totals']['same_tax_base']))
        # element: '/t/t[2]' , '<t t-foreach="tax_totals[\'subtotals\']" t-as="subtotal"/>'
        yield ''
        template_account_document_tax_totals_t_foreach_3 = ((values['tax_totals']['subtotals'])) or []
        if isinstance(template_account_document_tax_totals_t_foreach_3, Sized):
            values['subtotal_size'] = template_account_document_tax_totals_size_4 = len(template_account_document_tax_totals_t_foreach_3)
        elif (template_account_document_tax_totals_t_foreach_3).__class__ == int:
            values['subtotal_size'] = template_account_document_tax_totals_size_4 = template_account_document_tax_totals_t_foreach_3
            template_account_document_tax_totals_t_foreach_3 = range(template_account_document_tax_totals_size_4)
        else:
            template_account_document_tax_totals_size_4 = None
        template_account_document_tax_totals_has_value_5 = False
        if isinstance(template_account_document_tax_totals_t_foreach_3, Mapping):
            template_account_document_tax_totals_t_foreach_3 = template_account_document_tax_totals_t_foreach_3.items()
            template_account_document_tax_totals_has_value_5 = True
        for index, item in enumerate(template_account_document_tax_totals_t_foreach_3):
            values['subtotal_index'] = index
            if template_account_document_tax_totals_has_value_5:
                values['subtotal'], values['subtotal_value'] = item
            else:
                values['subtotal'] = values['subtotal_value'] = item
            values['subtotal_first'] = values['subtotal_index'] == 0
            if template_account_document_tax_totals_size_4 is not None:
                values['subtotal_last'] = index + 1 == template_account_document_tax_totals_size_4
            values['subtotal_odd'] = index % 2
            values['subtotal_even'] = not values['subtotal_odd']
            values['subtotal_parity'] = 'odd' if values['subtotal_odd'] else 'even'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t[2]/tr' , '<tr t-if="subtotal[\'tax_groups\']" class="o_subtotal"/>'
            yield ''
            if ((values['subtotal']['tax_groups'])):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'o_subtotal'
                yield '\n                <tr'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'tr'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t[2]/tr/td[1]/span' , '<span t-out="subtotal[\'name\']"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                    <td>\n                        '
                content = ((values['subtotal']['name']))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/tr/td[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="subtotal[\'name\']"/>'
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
                    yield template_text('account.document_tax_totals', lang, 'Untaxed Amount')
                    yield '</span>'
                # element: '/t/t[2]/tr/td[2]/span' , '<span t-att-class="oe_subtotal_footer_separator" t-out="subtotal[\'base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
                values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = ((values.get('oe_subtotal_footer_separator')))
                yield '\n                    </td>\n                    <td class="text-end">\n                        '
                content = ((values['subtotal']['base_amount_currency']))
                widget_attrs, content, force_display = self._get_widget(content, "subtotal['base_amount_currency']", 'span', values.pop('__qweb_options__', {}), values)
                if values.get('__qweb_attrs__') is None:
                    values['__qweb_attrs__'] = widget_attrs
                else:
                    values['__qweb_attrs__'].update(widget_attrs)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/tr/td[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-att-class="oe_subtotal_footer_separator" t-out="subtotal[\'base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
                    yield '27.00'
                    yield '</span>'
                yield '\n                    </td>\n                </tr>'
            # element: '/t/t[2]/t' , '<t t-foreach="subtotal[\'tax_groups\']" t-as="tax_group"/>'
            yield '\n'
            template_account_document_tax_totals_t_foreach_0 = ((values['subtotal']['tax_groups'])) or []
            if isinstance(template_account_document_tax_totals_t_foreach_0, Sized):
                values['tax_group_size'] = template_account_document_tax_totals_size_1 = len(template_account_document_tax_totals_t_foreach_0)
            elif (template_account_document_tax_totals_t_foreach_0).__class__ == int:
                values['tax_group_size'] = template_account_document_tax_totals_size_1 = template_account_document_tax_totals_t_foreach_0
                template_account_document_tax_totals_t_foreach_0 = range(template_account_document_tax_totals_size_1)
            else:
                template_account_document_tax_totals_size_1 = None
            template_account_document_tax_totals_has_value_2 = False
            if isinstance(template_account_document_tax_totals_t_foreach_0, Mapping):
                template_account_document_tax_totals_t_foreach_0 = template_account_document_tax_totals_t_foreach_0.items()
                template_account_document_tax_totals_has_value_2 = True
            for index, item in enumerate(template_account_document_tax_totals_t_foreach_0):
                values['tax_group_index'] = index
                if template_account_document_tax_totals_has_value_2:
                    values['tax_group'], values['tax_group_value'] = item
                else:
                    values['tax_group'] = values['tax_group_value'] = item
                values['tax_group_first'] = values['tax_group_index'] == 0
                if template_account_document_tax_totals_size_1 is not None:
                    values['tax_group_last'] = index + 1 == template_account_document_tax_totals_size_1
                values['tax_group_odd'] = index % 2
                values['tax_group_even'] = not values['tax_group_odd']
                values['tax_group_parity'] = 'odd' if values['tax_group_odd'] else 'even'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t[2]/t/tr/t[1]' , '<t t-if="same_tax_base or tax_group[\'display_base_amount_currency\'] is False"/>'
                yield '\n                    <tr class="o_taxes">'
                if ((values.get('same_tax_base') or values['tax_group']['display_base_amount_currency'] is False)):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t[2]/t/tr/t[1]/td[1]/span' , '<span t-out="tax_group[\'group_name\']"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                            <td style="max-width: 200px;">\n                                '
                    content = ((values['tax_group']['group_name']))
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/t/tr/t[1]/td[1]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="tax_group[\'group_name\']"/>'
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
                        yield template_text('account.document_tax_totals', lang, 'Tax 15%')
                        yield '</span>'
                    # element: '/t/t[2]/t/tr/t[1]/td[2]/span' , '<span class="text-nowrap" t-out="tax_group[\'tax_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                            </td>\n                            <td class="text-end o_price_total">\n                                '
                    content = ((values['tax_group']['tax_amount_currency']))
                    widget_attrs, content, force_display = self._get_widget(content, "tax_group['tax_amount_currency']", 'span', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = widget_attrs
                    else:
                        values['__qweb_attrs__'].update(widget_attrs)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/t/tr/t[1]/td[2]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span class="text-nowrap" t-out="tax_group[\'tax_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
                        yield '1.05'
                        yield '</span>'
                    yield '\n                            </td>'
                else:
                    # element: '/t/t[2]/t/tr/t[2]' , '<t t-else="" t-else-valid="True"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t[2]/t/tr/t[2]/td[1]/span[1]' , '<span t-out="tax_group[\'group_name\']"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                            <td>\n                                '
                    content = ((values['tax_group']['group_name']))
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/t/tr/t[2]/td[1]/span[1]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="tax_group[\'group_name\']"/>'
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
                        yield template_text('account.document_tax_totals', lang, 'Tax 15%')
                        yield '</span>'
                    # element: '/t/t[2]/t/tr/t[2]/td[1]/span[3]' , '<span class="text-nowrap" t-out="tax_group[\'display_base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield template_text('account.document_tax_totals', lang, '\n                                <span> on </span>\n                                ')
                    content = ((values['tax_group']['display_base_amount_currency']))
                    widget_attrs, content, force_display = self._get_widget(content, "tax_group['display_base_amount_currency']", 'span', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = widget_attrs
                    else:
                        values['__qweb_attrs__'].update(widget_attrs)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/t/tr/t[2]/td[1]/span[3]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span class="text-nowrap" t-out="tax_group[\'display_base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
                        yield '27.00'
                        yield '</span>'
                    # element: '/t/t[2]/t/tr/t[2]/td[2]/span' , '<span class="text-nowrap" t-out="tax_group[\'tax_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                            </td>\n                            <td class="text-end o_price_total">\n                                '
                    content = ((values['tax_group']['tax_amount_currency']))
                    widget_attrs, content, force_display = self._get_widget(content, "tax_group['tax_amount_currency']", 'span', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = widget_attrs
                    else:
                        values['__qweb_attrs__'].update(widget_attrs)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t[2]/t/tr/t[2]/td[2]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span class="text-nowrap" t-out="tax_group[\'tax_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
                        yield '4.05'
                        yield '</span>'
                    yield '\n                            </td>'
                yield '\n                    </tr>'
            yield ''
        # element: '/t/tr[1]' , '<tr t-if="\'cash_rounding_base_amount_currency\' in tax_totals"/>'
        yield '\n'
        if (('cash_rounding_base_amount_currency' in values.get('tax_totals'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/tr[1]/td[2]/span' , '<span t-out="tax_totals[\'cash_rounding_base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
            values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.document_tax_totals', lang, '>\n                <td>Rounding</td>\n                <td class="text-end">\n                    ')
            content = ((values['tax_totals']['cash_rounding_base_amount_currency']))
            widget_attrs, content, force_display = self._get_widget(content, "tax_totals['cash_rounding_base_amount_currency']", 'span', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/tr[1]/td[2]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-out="tax_totals[\'cash_rounding_base_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
                yield '0'
                yield '</span>'
            yield '\n                </td>\n            </tr>'
        # element: '/t/tr[2]/td[2]/strong' , '<strong t-out="tax_totals[\'total_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
        values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values.get('currency')}))
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.document_tax_totals', lang, '\n\n            \n            <tr class="o_total">\n                <td><strong>Total</strong></td>\n                <td class="text-end">\n                    ')
        content = ((values['tax_totals']['total_amount_currency']))
        widget_attrs, content, force_display = self._get_widget(content, "tax_totals['total_amount_currency']", 'strong', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = widget_attrs
        else:
            values['__qweb_attrs__'].update(widget_attrs)
        content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/tr[2]/td[2]/strong'
                self.env.context['_qweb_error_path_xml'][2] = '<strong t-out="tax_totals[\'total_amount_currency\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: currency}"/>'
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
            yield '31.05'
            yield '</strong>'
        yield '\n                </td>\n            </tr>'
def template_account_document_tax_totals(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account.document_tax_totals'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account.document_tax_totals'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account.document_tax_totals'] = code
    yield from template_account_document_tax_totals_content(self, values)
template_functions = {
    'template_account_document_tax_totals_content': template_account_document_tax_totals_content,
    'template_account_document_tax_totals': template_account_document_tax_totals,
}
