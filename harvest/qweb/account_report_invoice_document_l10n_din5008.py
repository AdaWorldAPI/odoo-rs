# account.report_invoice_document@l10n_din5008, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'account.report_invoice_document',
    'ref_name': 'account.report_invoice_document',
    'snippet_lang': False}
code = None
def template_account_report_invoice_document_t_set_1(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/t[3]' , '<t t-set="din5008_document_information"/>'
    # element: '/t/t/t[3]/div' , '<div class="information_block" t-if="o and o._name==\'account.move\'" t-attf-class="information_block #{\'snailmail\' if env.context.get(\'snailmail_layout\') else \'\'}"/>'
    yield ''
    if ((values.get('o') and values['o']._name=='account.move')):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'information_block'
        attrs['class'] = 'information_block %s' % (self._compile_to_str((('snailmail' if values['env'].context.get('snailmail_layout') else ''))),)
        yield '\n                    <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/t[3]/div/table/tr[1]' , '<tr t-if="o.name"/>'
        yield '>\n                        <table>'
        if ((values['o'].name)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[1]/td[2]/t' , '<t t-out="o.name"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Invoice No.</td>\n                                <td>')
            content = ((values['o'].name))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[1]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.name"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[2]' , '<tr t-if="o.invoice_date"/>'
        yield ''
        if ((values['o'].invoice_date)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[2]/td[2]/t' , '<t t-out="o.invoice_date" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
            values['__qweb_options__'] = (({'widget': 'date', 'format': 'dd.MM.yyyy'}))
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Invoice Date</td>\n                                <td>')
            content = ((values['o'].invoice_date))
            widget_attrs, content, force_display = self._get_widget(content, 'o.invoice_date', 't', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
            content = self._compile_to_str(content)
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[2]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.invoice_date" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
                    yield content
                else:
                    yield str(escape(content))
            else: values.pop('__qweb_attrs__', None)
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[3]' , '<tr t-if="o.invoice_date_due"/>'
        yield ''
        if ((values['o'].invoice_date_due)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[3]/td[2]/t' , '<t t-out="o.invoice_date_due" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
            values['__qweb_options__'] = (({'widget': 'date', 'format': 'dd.MM.yyyy'}))
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Invoice Date Due</td>\n                                <td>')
            content = ((values['o'].invoice_date_due))
            widget_attrs, content, force_display = self._get_widget(content, 'o.invoice_date_due', 't', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
            content = self._compile_to_str(content)
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[3]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.invoice_date_due" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
                    yield content
                else:
                    yield str(escape(content))
            else: values.pop('__qweb_attrs__', None)
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[4]' , '<tr t-if="o.delivery_date"/>'
        yield ''
        if ((values['o'].delivery_date)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[4]/td[2]/t' , '<t t-out="o.delivery_date" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
            values['__qweb_options__'] = (({'widget': 'date', 'format': 'dd.MM.yyyy'}))
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Delivery Date</td>\n                                <td>')
            content = ((values['o'].delivery_date))
            widget_attrs, content, force_display = self._get_widget(content, 'o.delivery_date', 't', values.pop('__qweb_options__', {}), values)
            if values.get('__qweb_attrs__') is None:
                values['__qweb_attrs__'] = widget_attrs
            else:
                values['__qweb_attrs__'].update(widget_attrs)
            content = self._compile_to_str(content)
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[4]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.delivery_date" t-options="{\'widget\': \'date\', \'format\': \'dd.MM.yyyy\'}"/>'
                    yield content
                else:
                    yield str(escape(content))
            else: values.pop('__qweb_attrs__', None)
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[5]' , '<tr t-if="o.invoice_incoterm_id"/>'
        yield ''
        if ((values['o'].invoice_incoterm_id)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[5]/td[2]' , '<td t-if="o.incoterm_location"/>'
            yield '>\n                                <td>Incoterm</td>'
            if ((values['o'].incoterm_location)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/t[3]/div/table/tr[5]/td[2]/span[1]' , '<span t-out="o.invoice_incoterm_id.code"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                                    '
                content = ((values['o'].invoice_incoterm_id.code))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[5]/td[2]/span[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="o.invoice_incoterm_id.code"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                # element: '/t/t/t[3]/div/table/tr[5]/td[2]/span[2]' , '<span t-out="o.incoterm_location"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ' - '
                content = ((values['o'].incoterm_location))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[5]/td[2]/span[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="o.incoterm_location"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                yield '\n                                </td>'
            else:
                # element: '/t/t/t[3]/div/table/tr[5]/td[3]' , '<td t-else="" t-out="o.invoice_incoterm_id.code" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                '
                content = ((values['o'].invoice_incoterm_id.code))
                if content is not None and content is not False:
                    yield '<td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '>'
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[5]/td[3]'
                        self.env.context['_qweb_error_path_xml'][2] = '<td t-else="" t-out="o.invoice_incoterm_id.code" t-else-valid="True"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</td>'
            yield '\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[6]' , '<tr t-if="o.invoice_origin"/>'
        yield ''
        if ((values['o'].invoice_origin)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[6]/td[2]/t' , '<t t-out="o.invoice_origin"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Source</td>\n                                <td>')
            content = ((values['o'].invoice_origin))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[6]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.invoice_origin"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/tr[7]' , '<tr t-if="o.ref"/>'
        yield ''
        if ((values['o'].ref)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/tr[7]/td[2]/t' , '<t t-out="o.ref"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <td>Reference</td>\n                                <td>')
            content = ((values['o'].ref))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/tr[7]/td[2]/t'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.ref"/>'
                    yield content
                else:
                    yield str(escape(content))
            yield '</td>\n                            </tr>'
        # element: '/t/t/t[3]/div/table/div' , '<div t-if="o.partner_id"/>'
        yield ''
        if ((values['o'].partner_id)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[3]/div/table/div/tr[2]' , '<tr t-if="o.partner_id.commercial_partner_id == o.partner_id and o.partner_id.commercial_partner_id.vat"/>'
            yield '>\n                                <tr><td colspan="2" style="height:20px;"></td></tr>'
            if ((values['o'].partner_id.commercial_partner_id == values['o'].partner_id and values['o'].partner_id.commercial_partner_id.vat)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <tr'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'tr'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/t[3]/div/table/div/tr[2]/td[2]/t' , '<t t-out="o.partner_id.commercial_partner_id.vat"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    <td>VAT</td>\n                                    <td>')
                content = ((values['o'].partner_id.commercial_partner_id.vat))
                if content is not None and content is not False:
                    if isinstance(content, QwebContent):
                        self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[3]/div/table/div/tr[2]/td[2]/t'
                        self.env.context['_qweb_error_path_xml'][2] = '<t t-out="o.partner_id.commercial_partner_id.vat"/>'
                        yield content
                    else:
                        yield str(escape(content))
                yield '</td>\n                                </tr>'
            yield '\n                            </div>'
        yield '\n                        </table>\n                    </div>'
    yield '\n                '
def template_account_report_invoice_document_t_set_2(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/t[4]' , '<t t-set="din5008_address_block"/>'
    # element: '/t/t/t[4]/t' , '<t t-if="o and o._name==\'account.move\'"/>'
    yield ''
    if ((values.get('o') and values['o']._name=='account.move')):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/t[4]/t/t[1]' , '<t t-set="commercial_partner" t-value="o.commercial_partner_id"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['commercial_partner'] = ((values['o'].commercial_partner_id))
        # element: '/t/t/t[4]/t/t[2]' , '<t t-set="invoice_partner" t-value="o.partner_id"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['invoice_partner'] = ((values['o'].partner_id))
        # element: '/t/t/t[4]/t/t[3]' , '<t t-set="delivery_partner" t-value="o.partner_shipping_id"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['delivery_partner'] = ((values['o'].partner_shipping_id))
        # element: '/t/t/t[4]/t/t[4]' , '<t t-set="different_partner_count" t-value="len({partner.id for partner in [o.partner_id.commercial_partner_id, o.partner_id, o.partner_shipping_id] if partner})"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n'
        values['different_partner_count'] = ((len({_arg_partner__.id for _arg_partner__ in [values['o'].partner_id.commercial_partner_id, values['o'].partner_id, values['o'].partner_shipping_id] if _arg_partner__})))
        # element: '/t/t/t[4]/t/tr' , '<tr t-if="different_partner_count &gt; 1"/>'
        yield ''
        if ((values.get('different_partner_count') > 1)):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/t[4]/t/tr/t[1]' , '<t t-if="delivery_partner and delivery_partner != commercial_partner"/>'
            yield '>'
            if ((values.get('delivery_partner') and values.get('delivery_partner') != values.get('commercial_partner'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/t[4]/t/tr/t[1]/td/address' , '<address t-esc="o.partner_shipping_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;, &quot;phone&quot;], &quot;no_marker&quot;: True}"/>'
                values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name", "phone"], "no_marker": True}))
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <td class="shipping_address">\n                                    <span class="fw-bold">Shipping Address:</span>\n                                    ')
                content = ((values['o'].partner_shipping_id))
                widget_attrs, content, force_display = self._get_widget(content, 'o.partner_shipping_id', 'address', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[4]/t/tr/t[1]/td/address'
                        self.env.context['_qweb_error_path_xml'][2] = '<address t-esc="o.partner_shipping_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;, &quot;phone&quot;], &quot;no_marker&quot;: True}"/>'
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
                yield '\n                                </td>'
            # element: '/t/t/t[4]/t/tr/t[2]' , '<t t-if="invoice_partner and invoice_partner != commercial_partner"/>'
            yield ''
            if ((values.get('invoice_partner') and values.get('invoice_partner') != values.get('commercial_partner'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/t[4]/t/tr/t[2]/td/address' , '<address class="mb-0" t-esc="o.commercial_partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;, &quot;phone&quot;], &quot;no_marker&quot;: True}"/>'
                values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name", "phone"], "no_marker": True}))
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'mb-0'
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <td class="shipping_address">\n                                    <span class="fw-bold">Beneficiary:</span>\n                                    ')
                content = ((values['o'].commercial_partner_id))
                widget_attrs, content, force_display = self._get_widget(content, 'o.commercial_partner_id', 'address', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[4]/t/tr/t[2]/td/address'
                        self.env.context['_qweb_error_path_xml'][2] = '<address class="mb-0" t-esc="o.commercial_partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;, &quot;phone&quot;], &quot;no_marker&quot;: True}"/>'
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
                # element: '/t/t/t[4]/t/tr/t[2]/td/div' , '<div t-if="o.commercial_partner_id.vat"/>'
                yield ''
                if ((values['o'].commercial_partner_id.vat)):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                    <div'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'div'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/t[4]/t/tr/t[2]/td/div/t[1]' , '<t t-if="o.commercial_partner_id.company_id.account_fiscal_country_id.vat_label" t-out="o.commercial_partner_id.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
                    yield '>'
                    if ((values['o'].commercial_partner_id.company_id.account_fiscal_country_id.vat_label)):
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['id'] = 'inv_tax_id_label'
                        yield '\n                                        '
                        content = ((values['o'].commercial_partner_id.company_id.account_fiscal_country_id.vat_label))
                        if content is not None and content is not False:
                            if isinstance(content, QwebContent):
                                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[4]/t/tr/t[2]/td/div/t[1]'
                                self.env.context['_qweb_error_path_xml'][2] = '<t t-if="o.commercial_partner_id.company_id.account_fiscal_country_id.vat_label" t-out="o.commercial_partner_id.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
                                yield content
                            else:
                                yield str(escape(content))
                    else:
                        # element: '/t/t/t[4]/t/tr/t[2]/td/div/t[2]' , '<t t-else="" t-else-valid="True"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                        Tax ID')
                    # element: '/t/t/t[4]/t/tr/t[2]/td/div/span' , '<span t-field="o.commercial_partner_id.vat"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ': '
                    field_attrs, content, force_display = self._get_field(((values['o'].commercial_partner_id)), 'vat', 'o.commercial_partner_id.vat', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/t[4]/t/tr/t[2]/td/div/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.commercial_partner_id.vat"/>'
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
                    yield '\n                                    </div>'
                yield '\n                                </td>'
            yield '\n                        </tr>'
        yield ''
    yield '\n                '
def template_account_report_invoice_document_t_set_3(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/t[5]' , '<t t-set="din5008_document_title"/>'
    # element: '/t/t/t[5]/span' , '<span t-if="o and o._name == \'account.move\'"/>'
    yield ''
    if ((values.get('o') and values['o']._name == 'account.move')):
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                    <span'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'span'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/t[5]/span/t[1]' , '<t t-if="o.move_type == \'out_invoice\'"/>'
        yield '>'
        if ((values['o'].move_type == 'out_invoice')):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/t[5]/span/t[1]/t[1]' , '<t t-if="o.state == \'posted\'"/>'
            yield ''
            if ((values['o'].state == 'posted')):
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Invoice')
            # element: '/t/t/t[5]/span/t[1]/t[2]' , '<t t-if="o.state == \'draft\'"/>'
            yield ''
            if ((values['o'].state == 'draft')):
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Draft Invoice')
            # element: '/t/t/t[5]/span/t[1]/t[3]' , '<t t-if="o.state == \'cancel\'"/>'
            yield ''
            if ((values['o'].state == 'cancel')):
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Cancelled Invoice')
            yield ''
        # element: '/t/t/t[5]/span/t[2]' , '<t t-if="o.move_type == \'out_refund\'"/>'
        yield ''
        if ((values['o'].move_type == 'out_refund')):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                        Credit Note')
        # element: '/t/t/t[5]/span/t[3]' , '<t t-if="                             o.move_type == \'in_refund\' and not (\'is_self_billing\' in o.journal_id._fields and o.journal_id.is_self_billing)"/>'
        yield ''
        if ((values['o'].move_type == 'in_refund' and not ('is_self_billing' in values['o'].journal_id._fields and values['o'].journal_id.is_self_billing))):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Vendor Credit Note')
        # element: '/t/t/t[5]/span/t[4]' , '<t t-if="                             o.move_type== \'in_refund\' and \'is_self_billing\' in o.journal_id._fields and o.journal_id.is_self_billing"/>'
        yield ''
        if ((values['o'].move_type== 'in_refund' and 'is_self_billing' in values['o'].journal_id._fields and values['o'].journal_id.is_self_billing)):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Self Billing Credit Note')
        # element: '/t/t/t[5]/span/t[5]' , '<t t-if="o.move_type == \'in_invoice\' and not (\'is_self_billing\' in o.journal_id._fields and o.journal_id.is_self_billing)"/>'
        yield ''
        if ((values['o'].move_type == 'in_invoice' and not ('is_self_billing' in values['o'].journal_id._fields and values['o'].journal_id.is_self_billing))):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Vendor Bill')
        # element: '/t/t/t[5]/span/t[6]' , '<t t-if="o.move_type == \'in_invoice\' and \'is_self_billing\' in o.journal_id._fields and o.journal_id.is_self_billing"/>'
        yield ''
        if ((values['o'].move_type == 'in_invoice' and 'is_self_billing' in values['o'].journal_id._fields and values['o'].journal_id.is_self_billing)):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                            Self Billing')
        yield '\n                    </span>'
    yield '\n                '
def template_account_report_invoice_document_t_set_4(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/div[1]/t[1]/div[1]/t' , '<t t-set="information_block" groups="account.group_delivery_invoice_address"/>'
    # element: '/t/t/div[1]/t[1]/div[1]/t/div/div' , '<div t-field="o.partner_shipping_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
    values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
    attrs = values['__qweb_attrs__'] = {}
    yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <div name="shipping_address_block">\n                                    <strong class="d-block mt-3">Shipping Address</strong>\n                                    ')
    field_attrs, content, force_display = self._get_field(((values['o'])), 'partner_shipping_id', 'o.partner_shipping_id', 'div', values.pop('__qweb_options__', {}), values)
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[1]/div[1]/t/div/div'
            self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.partner_shipping_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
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
    yield '\n                                </div>\n                            '
def template_account_report_invoice_document_t_set_5(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/div[1]/t[1]/div[2]/t' , '<t t-set="address"/>'
    # element: '/t/t/div[1]/t[1]/div[2]/t/address' , '<address class="mb-0" t-field="o.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
    values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
    attrs = values['__qweb_attrs__'] = {}
    attrs['class'] = 'mb-0'
    yield '\n                                '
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[1]/div[2]/t/address'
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
    # element: '/t/t/div[1]/t[1]/div[2]/t/div[1]' , '<div t-if="o.partner_id.vat" id="partner_vat_address_not_same_as_shipping"/>'
    yield ''
    if ((values['o'].partner_id.vat)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'partner_vat_address_not_same_as_shipping'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[1]/div[2]/t/div[1]/t[1]' , '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
        yield '>'
        if ((values['o'].company_id.account_fiscal_country_id.vat_label)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['id'] = 'inv_tax_id_label'
            yield '\n                                    '
            content = ((values['o'].company_id.account_fiscal_country_id.vat_label))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[1]/div[2]/t/div[1]/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
                    yield content
                else:
                    yield str(escape(content))
        else:
            # element: '/t/t/div[1]/t[1]/div[2]/t/div[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                    Tax ID')
        # element: '/t/t/div[1]/t[1]/div[2]/t/div[1]/span' , '<span t-field="o.partner_id.vat"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ': '
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'vat', 'o.partner_id.vat', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[1]/div[2]/t/div[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.partner_id.vat"/>'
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
        yield '\n                                </div>'
    # element: '/t/t/div[1]/t[1]/div[2]/t/div[2]' , '<div t-if="o.partner_id.country_code == \'MA\' and o.partner_id.company_registry"/>'
    yield ''
    if ((values['o'].partner_id.country_code == 'MA' and values['o'].partner_id.company_registry)):
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[1]/div[2]/t/div[2]/a' , '<a t-field="o.partner_id.company_registry"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    ICE: ')
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'company_registry', 'o.partner_id.company_registry', 'a', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = field_attrs
        else:
            values['__qweb_attrs__'].update(field_attrs)
        if content is not None and content is not False:
            content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[1]/div[2]/t/div[2]/a'
                self.env.context['_qweb_error_path_xml'][2] = '<a t-field="o.partner_id.company_registry"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</a>'
        elif force_display:
            yield '<a'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '</a>'
        else: values.pop('__qweb_attrs__', None)
        yield '\n                                </div>'
    yield '\n                            '
def template_account_report_invoice_document_t_set_6(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/div[1]/t[2]/div/t' , '<t t-set="address"/>'
    # element: '/t/t/div[1]/t[2]/div/t/address' , '<address class="mb-0" t-field="o.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
    values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
    attrs = values['__qweb_attrs__'] = {}
    attrs['class'] = 'mb-0'
    yield '\n                                '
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[2]/div/t/address'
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
    # element: '/t/t/div[1]/t[2]/div/t/div[1]' , '<div t-if="o.partner_id.vat" id="partner_vat_address_same_as_shipping"/>'
    yield ''
    if ((values['o'].partner_id.vat)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'partner_vat_address_same_as_shipping'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[2]/div/t/div[1]/t[1]' , '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
        yield '>'
        if ((values['o'].company_id.account_fiscal_country_id.vat_label)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['id'] = 'inv_tax_id_label'
            yield '\n                                    '
            content = ((values['o'].company_id.account_fiscal_country_id.vat_label))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[2]/div/t/div[1]/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
                    yield content
                else:
                    yield str(escape(content))
        else:
            # element: '/t/t/div[1]/t[2]/div/t/div[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                    Tax ID')
        # element: '/t/t/div[1]/t[2]/div/t/div[1]/span' , '<span t-field="o.partner_id.vat"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ': '
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'vat', 'o.partner_id.vat', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[2]/div/t/div[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.partner_id.vat"/>'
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
        yield '\n                                </div>'
    # element: '/t/t/div[1]/t[2]/div/t/div[2]' , '<div t-if="o.partner_id.country_code == \'MA\' and o.partner_id.company_registry"/>'
    yield ''
    if ((values['o'].partner_id.country_code == 'MA' and values['o'].partner_id.company_registry)):
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[2]/div/t/div[2]/a' , '<a t-field="o.partner_id.company_registry"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    ICE: ')
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'company_registry', 'o.partner_id.company_registry', 'a', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = field_attrs
        else:
            values['__qweb_attrs__'].update(field_attrs)
        if content is not None and content is not False:
            content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[2]/div/t/div[2]/a'
                self.env.context['_qweb_error_path_xml'][2] = '<a t-field="o.partner_id.company_registry"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</a>'
        elif force_display:
            yield '<a'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '</a>'
        else: values.pop('__qweb_attrs__', None)
        yield '\n                                </div>'
    yield '\n                            '
def template_account_report_invoice_document_t_set_7(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/div[1]/t[3]/div/t' , '<t t-set="address"/>'
    # element: '/t/t/div[1]/t[3]/div/t/address' , '<address class="mb-0" t-field="o.partner_id" t-options="{&quot;widget&quot;: &quot;contact&quot;, &quot;fields&quot;: [&quot;address&quot;, &quot;name&quot;], &quot;no_marker&quot;: True}"/>'
    values['__qweb_options__'] = (({"widget": "contact", "fields": ["address", "name"], "no_marker": True}))
    attrs = values['__qweb_attrs__'] = {}
    attrs['class'] = 'mb-0'
    yield '\n                                '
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[3]/div/t/address'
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
    # element: '/t/t/div[1]/t[3]/div/t/div[1]' , '<div t-if="o.partner_id.vat" id="partner_vat_no_shipping"/>'
    yield ''
    if ((values['o'].partner_id.vat)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'partner_vat_no_shipping'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[3]/div/t/div[1]/t[1]' , '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
        yield '>'
        if ((values['o'].company_id.account_fiscal_country_id.vat_label)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['id'] = 'inv_tax_id_label'
            yield '\n                                    '
            content = ((values['o'].company_id.account_fiscal_country_id.vat_label))
            if content is not None and content is not False:
                if isinstance(content, QwebContent):
                    self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[3]/div/t/div[1]/t[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<t t-if="o.company_id.account_fiscal_country_id.vat_label" t-out="o.company_id.account_fiscal_country_id.vat_label" id="inv_tax_id_label"/>'
                    yield content
                else:
                    yield str(escape(content))
        else:
            # element: '/t/t/div[1]/t[3]/div/t/div[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                    Tax ID')
        # element: '/t/t/div[1]/t[3]/div/t/div[1]/span' , '<span t-field="o.partner_id.vat"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ': '
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'vat', 'o.partner_id.vat', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[3]/div/t/div[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.partner_id.vat"/>'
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
        yield '\n                                </div>'
    # element: '/t/t/div[1]/t[3]/div/t/div[2]' , '<div t-if="o.partner_id.country_code == \'MA\' and o.partner_id.company_registry"/>'
    yield ''
    if ((values['o'].partner_id.country_code == 'MA' and values['o'].partner_id.company_registry)):
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/t[3]/div/t/div[2]/a' , '<a t-field="o.partner_id.company_registry"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    ICE: ')
        field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'company_registry', 'o.partner_id.company_registry', 'a', values.pop('__qweb_options__', {}), values)
        if values.get('__qweb_attrs__') is None:
            values['__qweb_attrs__'] = field_attrs
        else:
            values['__qweb_attrs__'].update(field_attrs)
        if content is not None and content is not False:
            content = self._compile_to_str(content)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/t[3]/div/t/div[2]/a'
                self.env.context['_qweb_error_path_xml'][2] = '<a t-field="o.partner_id.company_registry"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</a>'
        elif force_display:
            yield '<a'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            yield '</a>'
        else: values.pop('__qweb_attrs__', None)
        yield '\n                                </div>'
    yield '\n                            '
def template_account_report_invoice_document_t_set_8(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t/div[2]/div/t[1]' , '<t t-set="layout_document_title"/>'
    # element: '/t/t/div[2]/div/t[1]/t[1]' , '<t t-if="not proforma"/>'
    yield ''
    if ((not values.get('proforma'))):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/t[1]/t[1]/span[1]' , '<span t-if="o.move_type == \'out_invoice\' and o.state == \'posted\'"/>'
        yield ''
        if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'posted')):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/t[1]/t[1]/span[1]/t' , '<t name="invoice_title"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['name'] = 'invoice_title'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Invoice\n                                </span>')
        else:
            # element: '/t/t/div[2]/div/t[1]/t[1]/span[2]' , '<span t-elif="o.move_type == \'out_invoice\' and o.state == \'draft\'" t-else-valid="True"/>'
            yield ''
            if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'draft')):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/t[1]/t[1]/span[2]/t' , '<t name="draft_invoice_title"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'draft_invoice_title'
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Draft Invoice\n                                </span>')
            else:
                # element: '/t/t/div[2]/div/t[1]/t[1]/span[3]' , '<span t-elif="o.move_type == \'out_invoice\' and o.state == \'cancel\'" t-else-valid="True"/>'
                yield ''
                if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'cancel')):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                <span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/t[1]/t[1]/span[3]/t' , '<t name="cancelled_invoice_title"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'cancelled_invoice_title'
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Cancelled Invoice\n                                </span>')
                else:
                    # element: '/t/t/div[2]/div/t[1]/t[1]/span[4]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'posted\'" t-else-valid="True"/>'
                    yield ''
                    if ((values['o'].move_type == 'out_refund' and values['o'].state == 'posted')):
                        attrs = values['__qweb_attrs__'] = {}
                        yield '\n                                <span'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'span'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[2]/div/t[1]/t[1]/span[4]/t' , '<t name="credit_note_title"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['name'] = 'credit_note_title'
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Credit Note\n                                </span>')
                    else:
                        # element: '/t/t/div[2]/div/t[1]/t[1]/span[5]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'draft\'" t-else-valid="True"/>'
                        yield ''
                        if ((values['o'].move_type == 'out_refund' and values['o'].state == 'draft')):
                            attrs = values['__qweb_attrs__'] = {}
                            yield '\n                                <span'
                            attrs = values.pop('__qweb_attrs__', None)
                            if attrs:
                                tagName = 'span'
                                attrs = self._post_processing_att(tagName, attrs)
                                for name, value in attrs.items():
                                    if value or isinstance(value, str):
                                        yield f' {escape(str(name))}="{escape(str(value))}"'
                            # element: '/t/t/div[2]/div/t[1]/t[1]/span[5]/t' , '<t name="draft_credit_note_title"/>'
                            attrs = values['__qweb_attrs__'] = {}
                            attrs['name'] = 'draft_credit_note_title'
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Draft Credit Note\n                                </span>')
                        else:
                            # element: '/t/t/div[2]/div/t[1]/t[1]/span[6]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'cancel\'" t-else-valid="True"/>'
                            yield ''
                            if ((values['o'].move_type == 'out_refund' and values['o'].state == 'cancel')):
                                attrs = values['__qweb_attrs__'] = {}
                                yield '\n                                <span'
                                attrs = values.pop('__qweb_attrs__', None)
                                if attrs:
                                    tagName = 'span'
                                    attrs = self._post_processing_att(tagName, attrs)
                                    for name, value in attrs.items():
                                        if value or isinstance(value, str):
                                            yield f' {escape(str(name))}="{escape(str(value))}"'
                                # element: '/t/t/div[2]/div/t[1]/t[1]/span[6]/t' , '<t name="cancelled_credit_note_title"/>'
                                attrs = values['__qweb_attrs__'] = {}
                                attrs['name'] = 'cancelled_credit_note_title'
                                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Cancelled Credit Note\n                                </span>')
                            else:
                                # element: '/t/t/div[2]/div/t[1]/t[1]/span[7]' , '<span t-elif="o.move_type == \'in_refund\' and not o.journal_id.is_self_billing" t-else-valid="True"/>'
                                yield ''
                                if ((values['o'].move_type == 'in_refund' and not values['o'].journal_id.is_self_billing)):
                                    attrs = values['__qweb_attrs__'] = {}
                                    yield '\n                                <span'
                                    attrs = values.pop('__qweb_attrs__', None)
                                    if attrs:
                                        tagName = 'span'
                                        attrs = self._post_processing_att(tagName, attrs)
                                        for name, value in attrs.items():
                                            if value or isinstance(value, str):
                                                yield f' {escape(str(name))}="{escape(str(value))}"'
                                    # element: '/t/t/div[2]/div/t[1]/t[1]/span[7]/t' , '<t name="vendor_credit_note_title"/>'
                                    attrs = values['__qweb_attrs__'] = {}
                                    attrs['name'] = 'vendor_credit_note_title'
                                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Vendor Credit Note\n                                </span>')
                                else:
                                    # element: '/t/t/div[2]/div/t[1]/t[1]/span[8]' , '<span t-elif="o.move_type == \'in_refund\' and o.journal_id.is_self_billing" t-else-valid="True"/>'
                                    yield ''
                                    if ((values['o'].move_type == 'in_refund' and values['o'].journal_id.is_self_billing)):
                                        attrs = values['__qweb_attrs__'] = {}
                                        yield '\n                                <span'
                                        attrs = values.pop('__qweb_attrs__', None)
                                        if attrs:
                                            tagName = 'span'
                                            attrs = self._post_processing_att(tagName, attrs)
                                            for name, value in attrs.items():
                                                if value or isinstance(value, str):
                                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                                        # element: '/t/t/div[2]/div/t[1]/t[1]/span[8]/t' , '<t name="self_billing_credit_note_title"/>'
                                        attrs = values['__qweb_attrs__'] = {}
                                        attrs['name'] = 'self_billing_credit_note_title'
                                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Self Billing Credit Note\n                                </span>')
                                    else:
                                        # element: '/t/t/div[2]/div/t[1]/t[1]/span[9]' , '<span t-elif="o.move_type == \'in_invoice\' and not o.journal_id.is_self_billing" t-else-valid="True"/>'
                                        yield ''
                                        if ((values['o'].move_type == 'in_invoice' and not values['o'].journal_id.is_self_billing)):
                                            attrs = values['__qweb_attrs__'] = {}
                                            yield '\n                                <span'
                                            attrs = values.pop('__qweb_attrs__', None)
                                            if attrs:
                                                tagName = 'span'
                                                attrs = self._post_processing_att(tagName, attrs)
                                                for name, value in attrs.items():
                                                    if value or isinstance(value, str):
                                                        yield f' {escape(str(name))}="{escape(str(value))}"'
                                            # element: '/t/t/div[2]/div/t[1]/t[1]/span[9]/t' , '<t name="vendor_bill_title"/>'
                                            attrs = values['__qweb_attrs__'] = {}
                                            attrs['name'] = 'vendor_bill_title'
                                            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Vendor Bill\n                                </span>')
                                        else:
                                            # element: '/t/t/div[2]/div/t[1]/t[1]/span[10]' , '<span t-elif="o.move_type == \'in_invoice\' and o.journal_id.is_self_billing" t-else-valid="True"/>'
                                            yield ''
                                            if ((values['o'].move_type == 'in_invoice' and values['o'].journal_id.is_self_billing)):
                                                attrs = values['__qweb_attrs__'] = {}
                                                yield '\n                                <span'
                                                attrs = values.pop('__qweb_attrs__', None)
                                                if attrs:
                                                    tagName = 'span'
                                                    attrs = self._post_processing_att(tagName, attrs)
                                                    for name, value in attrs.items():
                                                        if value or isinstance(value, str):
                                                            yield f' {escape(str(name))}="{escape(str(value))}"'
                                                # element: '/t/t/div[2]/div/t[1]/t[1]/span[10]/t' , '<t name="self_billing_invoice_title"/>'
                                                attrs = values['__qweb_attrs__'] = {}
                                                attrs['name'] = 'self_billing_invoice_title'
                                                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Self Billing\n                                </span>')
        yield ''
    else:
        # element: '/t/t/div[2]/div/t[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/t[1]/t[2]/span[1]' , '<span t-if="o.move_type == \'out_invoice\' and o.state == \'posted\'"/>'
        yield ''
        if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'posted')):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                <span'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'span'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/t[1]/t[2]/span[1]/t' , '<t name="proforma_invoice_title"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['name'] = 'proforma_invoice_title'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Proforma Invoice\n                                </span>')
        else:
            # element: '/t/t/div[2]/div/t[1]/t[2]/span[2]' , '<span t-elif="o.move_type == \'out_invoice\' and o.state == \'draft\'" t-else-valid="True"/>'
            yield ''
            if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'draft')):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <span'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'span'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/t[1]/t[2]/span[2]/t' , '<t name="draft_proforma_invoice_title"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'draft_proforma_invoice_title'
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Draft Proforma Invoice\n                                </span>')
            else:
                # element: '/t/t/div[2]/div/t[1]/t[2]/span[3]' , '<span t-elif="o.move_type == \'out_invoice\' and o.state == \'cancel\'" t-else-valid="True"/>'
                yield ''
                if ((values['o'].move_type == 'out_invoice' and values['o'].state == 'cancel')):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                <span'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'span'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/t[1]/t[2]/span[3]/t' , '<t name="cancelled_proforma_invoice_title"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'cancelled_proforma_invoice_title'
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Cancelled Proforma Invoice\n                                </span>')
                else:
                    # element: '/t/t/div[2]/div/t[1]/t[2]/span[4]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'posted\'" t-else-valid="True"/>'
                    yield ''
                    if ((values['o'].move_type == 'out_refund' and values['o'].state == 'posted')):
                        attrs = values['__qweb_attrs__'] = {}
                        yield '\n                                <span'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'span'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[2]/div/t[1]/t[2]/span[4]/t' , '<t name="proforma_credit_note_title"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['name'] = 'proforma_credit_note_title'
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Proforma Credit Note\n                                </span>')
                    else:
                        # element: '/t/t/div[2]/div/t[1]/t[2]/span[5]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'draft\'" t-else-valid="True"/>'
                        yield ''
                        if ((values['o'].move_type == 'out_refund' and values['o'].state == 'draft')):
                            attrs = values['__qweb_attrs__'] = {}
                            yield '\n                                <span'
                            attrs = values.pop('__qweb_attrs__', None)
                            if attrs:
                                tagName = 'span'
                                attrs = self._post_processing_att(tagName, attrs)
                                for name, value in attrs.items():
                                    if value or isinstance(value, str):
                                        yield f' {escape(str(name))}="{escape(str(value))}"'
                            # element: '/t/t/div[2]/div/t[1]/t[2]/span[5]/t' , '<t name="draft_proforma_credit_note_title"/>'
                            attrs = values['__qweb_attrs__'] = {}
                            attrs['name'] = 'draft_proforma_credit_note_title'
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Draft Proforma Credit Note\n                                </span>')
                        else:
                            # element: '/t/t/div[2]/div/t[1]/t[2]/span[6]' , '<span t-elif="o.move_type == \'out_refund\' and o.state == \'cancel\'" t-else-valid="True"/>'
                            yield ''
                            if ((values['o'].move_type == 'out_refund' and values['o'].state == 'cancel')):
                                attrs = values['__qweb_attrs__'] = {}
                                yield '\n                                <span'
                                attrs = values.pop('__qweb_attrs__', None)
                                if attrs:
                                    tagName = 'span'
                                    attrs = self._post_processing_att(tagName, attrs)
                                    for name, value in attrs.items():
                                        if value or isinstance(value, str):
                                            yield f' {escape(str(name))}="{escape(str(value))}"'
                                # element: '/t/t/div[2]/div/t[1]/t[2]/span[6]/t' , '<t name="cancelled_proforma_credit_note_title"/>'
                                attrs = values['__qweb_attrs__'] = {}
                                attrs['name'] = 'cancelled_proforma_credit_note_title'
                                yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Cancelled Proforma Credit Note\n                                </span>')
                            else:
                                # element: '/t/t/div[2]/div/t[1]/t[2]/span[7]' , '<span t-elif="o.move_type == \'in_refund\'" t-else-valid="True"/>'
                                yield ''
                                if ((values['o'].move_type == 'in_refund')):
                                    attrs = values['__qweb_attrs__'] = {}
                                    yield '\n                                <span'
                                    attrs = values.pop('__qweb_attrs__', None)
                                    if attrs:
                                        tagName = 'span'
                                        attrs = self._post_processing_att(tagName, attrs)
                                        for name, value in attrs.items():
                                            if value or isinstance(value, str):
                                                yield f' {escape(str(name))}="{escape(str(value))}"'
                                    # element: '/t/t/div[2]/div/t[1]/t[2]/span[7]/t' , '<t name="proforma_vendor_credit_note_title"/>'
                                    attrs = values['__qweb_attrs__'] = {}
                                    attrs['name'] = 'proforma_vendor_credit_note_title'
                                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Proforma Vendor Credit Note\n                                </span>')
                                else:
                                    # element: '/t/t/div[2]/div/t[1]/t[2]/span[8]' , '<span t-elif="o.move_type == \'in_invoice\'" t-else-valid="True"/>'
                                    yield ''
                                    if ((values['o'].move_type == 'in_invoice')):
                                        attrs = values['__qweb_attrs__'] = {}
                                        yield '\n                                <span'
                                        attrs = values.pop('__qweb_attrs__', None)
                                        if attrs:
                                            tagName = 'span'
                                            attrs = self._post_processing_att(tagName, attrs)
                                            for name, value in attrs.items():
                                                if value or isinstance(value, str):
                                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                                        # element: '/t/t/div[2]/div/t[1]/t[2]/span[8]/t' , '<t name="proforma_vendor_bill_title"/>'
                                        attrs = values['__qweb_attrs__'] = {}
                                        attrs['name'] = 'proforma_vendor_bill_title'
                                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    Proforma Vendor Bill\n                                </span>')
        yield ''
    # element: '/t/t/div[2]/div/t[1]/span' , '<span t-if="o.name and o.name != \'/\'" t-field="o.name"/>'
    yield ''
    if ((values['o'].name and values['o'].name != '/')):
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                            '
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/t[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="o.name and o.name != \'/\'" t-field="o.name"/>'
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
            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'INV/2023/0001')
            yield '</span>'
    yield '\n                        '
def template_account_report_invoice_document_t_call_15(self, values):
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]' , '<t t-if="o.tax_totals" t-call="account.document_tax_totals"/>'
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]/t[1]' , '<t t-set="tax_totals" t-value="o.tax_totals"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['tax_totals'] = ((values['o'].tax_totals))
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]/t[2]' , '<t t-set="currency" t-value="o.currency_id"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['currency'] = ((values['o'].currency_id))
    yield '\n                                            '
def template_account_report_invoice_document_t_call_0(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_invoice_document']['lang']
    # element: '/t/t' , '<t t-call="web.external_layout"/>'
    # element: '/t/t/t[1]' , '<t t-set="o" t-value="o.with_context(lang=lang)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['o'] = ((values['o'].with_context(lang=values.get('lang'))))
    # element: '/t/t/t[2]' , '<t t-set="forced_vat" t-value="o.fiscal_position_id.foreign_vat"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['forced_vat'] = ((values['o'].fiscal_position_id.foreign_vat))
    # element: '/t/t/t[3]' , '<t t-set="din5008_document_information"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['din5008_document_information'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_1', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/t[3]', '<t t-set="din5008_document_information"/>')))
    # element: '/t/t/t[4]' , '<t t-set="din5008_address_block"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n'
    values['din5008_address_block'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_2', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/t[4]', '<t t-set="din5008_address_block"/>')))
    # element: '/t/t/t[5]' , '<t t-set="din5008_document_title"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n'
    values['din5008_document_title'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_3', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/t[5]', '<t t-set="din5008_document_title"/>')))
    # element: '/t/t/div[1]/t[1]' , '<t t-if="o.partner_shipping_id and (o.partner_shipping_id != o.partner_id)"/>'
    yield ' \n                <div class="row">'
    if ((values['o'].partner_shipping_id and (values['o'].partner_shipping_id != values['o'].partner_id))):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[1]/t[1]/div[1]/t' , '<t t-set="information_block" groups="account.group_delivery_invoice_address"/>'
        yield '\n                        <div class="col-6">'
        if self.env.user.has_groups('account.group_delivery_invoice_address'):
            attrs = values['__qweb_attrs__'] = {}
            values['information_block'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_4', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/div[1]/t[1]/div[1]/t', '<t t-set="information_block" groups="account.group_delivery_invoice_address"/>')))
        # element: '/t/t/div[1]/t[1]/div[2]/t' , '<t t-set="address"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                        </div>\n                        <div class="col-6" name="address_not_same_as_shipping">'
        values['address'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_5', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/div[1]/t[1]/div[2]/t', '<t t-set="address"/>')))
        yield '\n                        </div>'
    else:
        # element: '/t/t/div[1]/t[2]' , '<t t-elif="o.partner_shipping_id and (o.partner_shipping_id == o.partner_id)" t-else-valid="True"/>'
        if ((values['o'].partner_shipping_id and (values['o'].partner_shipping_id == values['o'].partner_id))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[1]/t[2]/div/t' , '<t t-set="address"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <div class="offset-col-6 col-6" name="address_same_as_shipping">'
            values['address'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_6', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/div[1]/t[2]/div/t', '<t t-set="address"/>')))
            yield '\n                        </div>'
        else:
            # element: '/t/t/div[1]/t[3]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[1]/t[3]/div/t' , '<t t-set="address"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                        <div class="offset-col-6 col-6" name="no_shipping">'
            values['address'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_7', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/div[1]/t[3]/div/t', '<t t-set="address"/>')))
            yield '\n                        </div>'
    # element: '/t/t/div[2]/div/t[1]' , '<t t-set="layout_document_title"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n                </div>\n                <div class="clearfix invoice_main">\n                    <div class="page mb-4">'
    values['layout_document_title'] = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_set_8', values.copy(), 'root', 't-set', (template_options['ref'], '/t/t/div[2]/div/t[1]', '<t t-set="layout_document_title"/>')))
    # element: '/t/t/div[2]/div/div[2]' , '<div id="informations" class="row mb-4" t-if="o.invoice_date or (o.invoice_date_due and o.move_type == \'out_invoice\' and o.state == \'posted\') or o.delivery_date or o.invoice_origin or o.partner_id.ref or o.ref or o.invoice_incoterm_id"/>'
    yield '\n                        <div class="oe_structure"></div>'
    if ((values['o'].invoice_date or (values['o'].invoice_date_due and values['o'].move_type == 'out_invoice' and values['o'].state == 'posted') or values['o'].delivery_date or values['o'].invoice_origin or values['o'].partner_id.ref or values['o'].ref or values['o'].invoice_incoterm_id)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'informations'
        attrs['class'] = 'row mb-4'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[2]/div[1]' , '<div class="col" t-if="o.invoice_date" name="invoice_date"/>'
        yield '>'
        if ((values['o'].invoice_date)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'invoice_date'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[1]/t[1]' , '<t t-if="o.move_type == \'out_invoice\'"/>'
            yield '>'
            if ((values['o'].move_type == 'out_invoice')):
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <strong>Invoice Date</strong>')
            else:
                # element: '/t/t/div[2]/div/div[2]/div[1]/t[2]' , '<t t-elif="o.move_type == \'out_refund\'" t-else-valid="True"/>'
                yield ''
                if ((values['o'].move_type == 'out_refund')):
                    attrs = values['__qweb_attrs__'] = {}
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <strong>Credit Note Date</strong>')
                else:
                    # element: '/t/t/div[2]/div/div[2]/div[1]/t[3]' , '<t t-elif="o.move_type == \'out_receipt\'" t-else-valid="True"/>'
                    yield ''
                    if ((values['o'].move_type == 'out_receipt')):
                        attrs = values['__qweb_attrs__'] = {}
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <strong>Receipt Date</strong>')
                    else:
                        # element: '/t/t/div[2]/div/div[2]/div[1]/t[4]' , '<t t-else="" t-else-valid="True"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                <strong>Date</strong>')
            # element: '/t/t/div[2]/div/div[2]/div[1]/div' , '<div t-field="o.invoice_date"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '\n                                '
            field_attrs, content, force_display = self._get_field(((values['o'])), 'invoice_date', 'o.invoice_date', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[1]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.invoice_date"/>'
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
                yield '2023-09-12'
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[2]' , '<div class="col" t-if="o.invoice_date_due and o.move_type == \'out_invoice\' and o.state == \'posted\'" name="due_date"/>'
        yield ''
        if ((values['o'].invoice_date_due and values['o'].move_type == 'out_invoice' and values['o'].state == 'posted')):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'due_date'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[2]/div' , '<div t-field="o.invoice_date_due"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Due Date</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'invoice_date_due', 'o.invoice_date_due', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[2]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.invoice_date_due"/>'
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
                yield '2023-10-31'
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[3]' , '<div class="col" t-if="o.taxable_supply_date and o.show_taxable_supply_date" name="taxable_supply_date"/>'
        yield ''
        if ((values['o'].taxable_supply_date and values['o'].show_taxable_supply_date)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'taxable_supply_date'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[3]/div' , '<div t-field="o.taxable_supply_date"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Taxable Supply</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'taxable_supply_date', 'o.taxable_supply_date', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[3]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.taxable_supply_date"/>'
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
                yield '2023-10-31'
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[4]' , '<div class="col" t-if="o.delivery_date" name="delivery_date"/>'
        yield ''
        if ((values['o'].delivery_date)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'delivery_date'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[4]/div' , '<div t-field="o.delivery_date"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Delivery Date</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'delivery_date', 'o.delivery_date', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[4]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.delivery_date"/>'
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
                yield '2023-09-25'
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[5]' , '<div class="col" t-if="o.invoice_origin" name="origin"/>'
        yield ''
        if ((values['o'].invoice_origin)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'origin'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[5]/div' , '<div t-field="o.invoice_origin"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Source</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'invoice_origin', 'o.invoice_origin', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[5]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.invoice_origin"/>'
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
                yield template_text('account.report_invoice_document@l10n_din5008', lang, 'SO123')
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[6]' , '<div class="col" t-if="o.partner_id.ref" name="customer_code"/>'
        yield ''
        if ((values['o'].partner_id.ref)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'customer_code'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[6]/div' , '<div t-field="o.partner_id.ref"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Customer Code</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'].partner_id)), 'ref', 'o.partner_id.ref', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[6]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.partner_id.ref"/>'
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
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[7]' , '<div class="col" t-if="o.ref" name="reference"/>'
        yield ''
        if ((values['o'].ref)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'reference'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[7]/div' , '<div t-field="o.ref"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Reference</strong>\n                                ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'ref', 'o.ref', 'div', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[7]/div'
                    self.env.context['_qweb_error_path_xml'][2] = '<div t-field="o.ref"/>'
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
                yield template_text('account.report_invoice_document@l10n_din5008', lang, 'INV/2023/00001')
                yield '</div>'
            yield '\n                            </div>'
        # element: '/t/t/div[2]/div/div[2]/div[8]' , '<div class="col" t-if="o.invoice_incoterm_id" name="incoterm_id"/>'
        yield ''
        if ((values['o'].invoice_incoterm_id)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'col'
            attrs['name'] = 'incoterm_id'
            yield '\n                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[2]/div[8]/div[1]' , '<div t-if="o.incoterm_location"/>'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                <strong>Incoterm</strong>')
            if ((values['o'].incoterm_location)):
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <div'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'div'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/div[2]/div[8]/div[1]/span[1]' , '<span t-field="o.invoice_incoterm_id.code"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                                    '
                field_attrs, content, force_display = self._get_field(((values['o'].invoice_incoterm_id)), 'code', 'o.invoice_incoterm_id.code', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[8]/div[1]/span[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.invoice_incoterm_id.code"/>'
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
                # element: '/t/t/div[2]/div/div[2]/div[8]/div[1]/span[2]' , '<span t-field="o.incoterm_location"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ' <br/>\n                                    '
                field_attrs, content, force_display = self._get_field(((values['o'])), 'incoterm_location', 'o.incoterm_location', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[8]/div[1]/span[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.incoterm_location"/>'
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
                yield '\n                                </div>'
            else:
                # element: '/t/t/div[2]/div/div[2]/div[8]/div[2]' , '<div t-else="" t-field="o.invoice_incoterm_id.code" class="m-0" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'm-0'
                yield '\n                                '
                field_attrs, content, force_display = self._get_field(((values['o'].invoice_incoterm_id)), 'code', 'o.invoice_incoterm_id.code', 'div', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[2]/div[8]/div[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<div t-else="" t-field="o.invoice_incoterm_id.code" class="m-0" t-else-valid="True"/>'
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
            yield '\n                            </div>'
        yield '\n                        </div>'
    # element: '/t/t/div[2]/div/t[2]' , '<t t-set="lines_to_report" t-value="o._get_move_lines_to_report()"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n'
    values['lines_to_report'] = ((values['o']._get_move_lines_to_report()))
    # element: '/t/t/div[2]/div/t[3]' , '<t t-set="display_discount" t-value="any(l.discount for l in lines_to_report)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['display_discount'] = ((any(_arg_l__.discount for _arg_l__ in values.get('lines_to_report'))))
    # element: '/t/t/div[2]/div/t[4]' , '<t t-set="display_taxes" t-value="any(l.tax_ids for l in o.invoice_line_ids)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['display_taxes'] = ((any(_arg_l__.tax_ids for _arg_l__ in values['o'].invoice_line_ids)))
    # element: '/t/t/div[2]/div/t[5]' , '<t t-set="has_long_desc" t-value="any(line.name and line.name.count(\'\\n\') &gt; 30 for line in o.invoice_line_ids if line.name)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n                        <div class="oe_structure"></div>'
    values['has_long_desc'] = ((any(_arg_line__.name and _arg_line__.name.count('\n') > 30 for _arg_line__ in values['o'].invoice_line_ids if _arg_line__.name)))
    # element: '/t/t/div[2]/div/table/thead' , '<thead t-attf-style="#{has_long_desc and \'display: table-row-group;\' or \'\'}"/>'
    attrs = values['__qweb_attrs__'] = {}
    attrs['style'] = '%s' % (self._compile_to_str(((values.get('has_long_desc') and 'display: table-row-group;' or ''))),)
    yield '\n                        <table class="o_has_total_table table o_main_table table-borderless mb-0" name="invoice_line_table">\n                            <thead'
    attrs = values.pop('__qweb_attrs__', None)
    if attrs:
        tagName = 'thead'
        attrs = self._post_processing_att(tagName, attrs)
        for name, value in attrs.items():
            if value or isinstance(value, str):
                yield f' {escape(str(name))}="{escape(str(value))}"'
    # element: '/t/t/div[2]/div/table/thead/tr/t' , '<t t-if="o.company_id.has_position_column"/>'
    yield '>\n                                <tr>'
    if ((values['o'].company_id.has_position_column)):
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                    <th name="th_position" class="text-start">Position</th>')
    # element: '/t/t/div[2]/div/table/thead/tr/th[3]' , '<th name="th_priceunit" t-attf-class="text-end text-nowrap {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
    attrs = values['__qweb_attrs__'] = {}
    attrs['name'] = 'th_priceunit'
    attrs['class'] = 'text-end text-nowrap %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
    yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                    <th name="th_description" class="text-start"><span>Description</span></th>\n                                    <th name="th_quantity" class="text-end"><span>Quantity</span></th>\n                                    <th')
    attrs = values.pop('__qweb_attrs__', None)
    if attrs:
        tagName = 'th'
        attrs = self._post_processing_att(tagName, attrs)
        for name, value in attrs.items():
            if value or isinstance(value, str):
                yield f' {escape(str(name))}="{escape(str(value))}"'
    # element: '/t/t/div[2]/div/table/thead/tr/th[4]' , '<th name="th_discount" t-if="display_discount" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
    yield template_text('account.report_invoice_document@l10n_din5008', lang, '><span>Unit Price</span></th>')
    if ((values.get('display_discount'))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'th_discount'
        attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
        yield '\n                                    <th'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'th'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                        <span>Disc.%</span>\n                                    </th>')
    # element: '/t/t/div[2]/div/table/thead/tr/th[5]' , '<th name="th_taxes" t-if="display_taxes" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
    yield ''
    if ((values.get('display_taxes'))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'th_taxes'
        attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
        yield '\n                                    <th'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'th'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '><span>Taxes</span></th>')
    # element: '/t/t/div[2]/div/table/tbody/t[1]' , '<t t-if="o.company_id.has_position_column"/>'
    yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                    <th name="th_subtotal" class="text-end">\n                                        <span>Amount</span>\n                                    </th>\n                                </tr>\n                            </thead>\n                            <tbody class="invoice_tbody">')
    if ((values['o'].company_id.has_position_column)):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/table/tbody/t[1]/t' , '<t t-set="line_number" t-value="1"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['line_number'] = ((1))
        yield ''
    # element: '/t/t/div[2]/div/table/tbody/t[2]' , '<t t-set="lines" t-value="o.invoice_line_ids.sorted(key=lambda l: (-l.sequence, l.date, l.move_name, -l.id), reverse=True)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['lines'] = ((values['o'].invoice_line_ids.sorted(key=lambda _arg_l__: (-_arg_l__.sequence, _arg_l__.date, _arg_l__.move_name, -_arg_l__.id), reverse=True)))
    # element: '/t/t/div[2]/div/table/tbody/t[3]' , '<t t-set="current_section" t-value="None"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['current_section'] = ((None))
    # element: '/t/t/div[2]/div/table/tbody/t[4]' , '<t t-set="current_subsection" t-value="None"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['current_subsection'] = ((None))
    # element: '/t/t/div[2]/div/table/tbody/t[5]' , '<t t-foreach="lines_to_report" t-as="line"/>'
    yield '\n'
    template_account_report_invoice_document_t_foreach_12 = ((values.get('lines_to_report'))) or []
    if isinstance(template_account_report_invoice_document_t_foreach_12, Sized):
        values['line_size'] = template_account_report_invoice_document_size_13 = len(template_account_report_invoice_document_t_foreach_12)
    elif (template_account_report_invoice_document_t_foreach_12).__class__ == int:
        values['line_size'] = template_account_report_invoice_document_size_13 = template_account_report_invoice_document_t_foreach_12
        template_account_report_invoice_document_t_foreach_12 = range(template_account_report_invoice_document_size_13)
    else:
        template_account_report_invoice_document_size_13 = None
    template_account_report_invoice_document_has_value_14 = False
    if isinstance(template_account_report_invoice_document_t_foreach_12, Mapping):
        template_account_report_invoice_document_t_foreach_12 = template_account_report_invoice_document_t_foreach_12.items()
        template_account_report_invoice_document_has_value_14 = True
    for index, item in enumerate(template_account_report_invoice_document_t_foreach_12):
        values['line_index'] = index
        if template_account_report_invoice_document_has_value_14:
            values['line'], values['line_value'] = item
        else:
            values['line'] = values['line_value'] = item
        values['line_first'] = values['line_index'] == 0
        if template_account_report_invoice_document_size_13 is not None:
            values['line_last'] = index + 1 == template_account_report_invoice_document_size_13
        values['line_odd'] = index % 2
        values['line_even'] = not values['line_odd']
        values['line_parity'] = 'odd' if values['line_odd'] else 'even'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[1]' , '<t t-set="is_note" t-value="line.display_type == \'line_note\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['is_note'] = ((values['line'].display_type == 'line_note'))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[2]' , '<t t-set="is_section" t-value="line.display_type == \'line_section\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['is_section'] = ((values['line'].display_type == 'line_section'))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[3]' , '<t t-set="is_subsection" t-value="line.display_type == \'line_subsection\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['is_subsection'] = ((values['line'].display_type == 'line_subsection'))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[4]' , '<t t-set="is_product" t-value="line.display_type == \'product\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['is_product'] = ((values['line'].display_type == 'product'))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[5]' , '<t t-if="is_section"/>'
        yield '\n'
        if ((values.get('is_section'))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[5]/t[1]' , '<t t-set="current_section" t-value="line"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['current_section'] = ((values.get('line')))
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[5]/t[2]' , '<t t-set="current_subsection" t-value="None"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['current_subsection'] = ((None))
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[5]/t[3]' , '<t t-set="line_padding" t-value="0"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['line_padding'] = ((0))
            yield ''
        else:
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[6]' , '<t t-elif="is_subsection" t-else-valid="True"/>'
            if ((values.get('is_subsection'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[6]/t[1]' , '<t t-set="current_subsection" t-value="line"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['current_subsection'] = ((values.get('line')))
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[6]/t[2]' , '<t t-set="line_padding" t-value="3"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['line_padding'] = ((3))
                yield ''
            else:
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[7]' , '<t t-else="" t-else-valid="True"/>'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[7]/t' , '<t t-set="line_padding" t-value="4 if current_subsection else (3 if current_section else 0)"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['line_padding'] = ((4 if values.get('current_subsection') else (3 if values.get('current_section') else 0)))
                yield ''
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[8]' , '<t t-set="padding_class" t-value="line_padding and (\'px-\' + str(line_padding)) or \'\'"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['padding_class'] = ((values.get('line_padding') and ('px-' + str(values.get('line_padding'))) or ''))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[9]' , '<t t-set="hide_details" t-value="line.collapse_composition"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['hide_details'] = ((values['line'].collapse_composition))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[10]' , '<t t-set="hide_prices" t-value="line.collapse_prices"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['hide_prices'] = ((values['line'].collapse_prices))
        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]' , '<t t-if="not hide_details and not hide_prices"/>'
        yield '\n'
        if ((not values.get('hide_details') and not values.get('hide_prices'))):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr' , '<tr t-att-class="                                             \'fw-bolder o_line_section\' if is_section else                                             \'fw-bold o_line_subsection\' if is_subsection else                                             \'fst-italic o_line_note\' if is_note                                             else \'\'"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = (('fw-bolder o_line_section' if values.get('is_section') else                                             'fw-bold o_line_subsection' if values.get('is_subsection') else                                             'fst-italic o_line_note' if values.get('is_note')                                             else ''))
            yield '\n                                        <tr'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'tr'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[1]' , '<t t-set="line_colspan" t-value="3 + (1 if display_discount else 0) + (1 if display_taxes and not line.tax_ids else 0)"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            values['line_colspan'] = ((3 + (1 if values.get('display_discount') else 0) + (1 if values.get('display_taxes') and not values['line'].tax_ids else 0)))
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]' , '<t t-if="is_product" name="account_invoice_line_accountable"/>'
            yield ''
            if ((values.get('is_product'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'account_invoice_line_accountable'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/t[1]' , '<t t-if="o.company_id.has_position_column"/>'
                yield ''
                if ((values['o'].company_id.has_position_column)):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/t[1]/td' , '<td class="text-start" t-esc="line_number"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-start'
                    yield '\n                    '
                    content = ((values.get('line_number')))
                    if content is not None and content is not False:
                        yield '<td'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'td'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        yield '>'
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/t[1]/td'
                            self.env.context['_qweb_error_path_xml'][2] = '<td class="text-start" t-esc="line_number"/>'
                            yield content
                        else:
                            yield str(escape(content))
                        yield '</td>'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/t[1]/t' , '<t t-set="line_number" t-value="line_number+1"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['line_number'] = ((values.get('line_number')+1))
                    yield ''
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[1]' , '<td name="account_invoice_line_name" t-att-class="padding_class"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'account_invoice_line_name'
                attrs['class'] = ((values.get('padding_class')))
                yield '\n                                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[1]/span' , '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
                yield '>'
                if ((values['line'].name)):
                    values['__qweb_options__'] = (({'widget': 'text'}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['dir'] = 'auto'
                    yield '\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'name', 'line.name', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[1]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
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
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Bacon Burger')
                        yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[1]' , '<span t-field="line.quantity" class="text-nowrap"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'text-nowrap'
                yield '\n                                                </td>\n                                                <td name="td_quantity" class="o_td_quantity text-end">\n                                                    '
                field_attrs, content, force_display = self._get_field(((values['line'])), 'quantity', 'line.quantity', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="line.quantity" class="text-nowrap"/>'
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
                    yield '3.00'
                    yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[2]' , '<span t-field="line.product_uom_id" groups="uom.group_uom"/>'
                yield ''
                if self.env.user.has_groups('uom.group_uom'):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'product_uom_id', 'line.product_uom_id', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[2]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="line.product_uom_id" groups="uom.group_uom"/>'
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
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, 'units')
                        yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]' , '<span t-if="line.product_uom_id != line.product_id.uom_id" groups="uom.group_uom" class="text-muted small"/>'
                yield ''
                if self.env.user.has_groups('uom.group_uom'):
                    yield ''
                    if ((values['line'].product_uom_id != values['line'].product_id.uom_id)):
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['class'] = 'text-muted small'
                        yield '\n                                                    <span'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'span'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]/t' , '<t t-set="product_uom_qty" t-value="line.product_uom_id._compute_quantity(line.quantity, line.product_id.uom_id)"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield '>\n                                                        <br/>'
                        values['product_uom_qty'] = ((values['line'].product_uom_id._compute_quantity(values['line'].quantity, values['line'].product_id.uom_id)))
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]/span[1]' , '<span t-out="product_uom_qty" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}" data-oe-demo="3.00"/>'
                        values['__qweb_options__'] = (({'widget': 'float', 'decimal_precision': 'Product Unit'}))
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['data-oe-demo'] = '3.00'
                        yield '\n                                                        '
                        content = ((values.get('product_uom_qty')))
                        widget_attrs, content, force_display = self._get_widget(content, 'product_uom_qty', 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]/span[1]'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-out="product_uom_qty" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}" data-oe-demo="3.00"/>'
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
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]/span[2]' , '<span t-field="line.product_id.uom_id" data-oe-demo="units"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['data-oe-demo'] = 'units'
                        yield ' '
                        field_attrs, content, force_display = self._get_field(((values['line'].product_id)), 'uom_id', 'line.product_id.uom_id', 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[2]/span[3]/span[2]'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="line.product_id.uom_id" data-oe-demo="units"/>'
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
                        yield '\n                                                    </span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[3]' , '<td name="td_price_unit" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'td_price_unit'
                attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
                yield '\n                                                </td>\n                                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[3]/span' , '<span t-if="not hide_prices" class="text-nowrap" t-field="line.price_unit" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
                yield '>'
                if ((not values.get('hide_prices'))):
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'price_unit', 'line.price_unit', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[3]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="not hide_prices" class="text-nowrap" t-field="line.price_unit" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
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
                        yield '9.00'
                        yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[4]' , '<td name="td_discount" t-if="display_discount" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
                yield '\n                                                </td>'
                if ((values.get('display_discount'))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_discount'
                    attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[4]/span' , '<span class="text-nowrap" t-field="line.discount"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '>\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'discount', 'line.discount', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[4]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span class="text-nowrap" t-field="line.discount"/>'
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
                    yield '\n                                                </td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/t[2]' , '<t t-set="taxes" t-value="\', \'.join(tax.tax_label for tax in line.tax_ids if tax.tax_label)"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['taxes'] = ((', '.join(_arg_tax__.tax_label for _arg_tax__ in values['line'].tax_ids if _arg_tax__.tax_label)))
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[5]' , '<td name="td_taxes" t-if="display_taxes" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }} {{ \'text-nowrap\' if len(taxes) &lt; 10 else \'\' }}"/>'
                yield ''
                if ((values.get('display_taxes'))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_taxes'
                    attrs['class'] = 'text-end %s %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))), self._compile_to_str((('text-nowrap' if len(values.get('taxes')) < 10 else ''))),)
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[5]/span' , '<span t-if="not hide_prices" t-out="taxes" id="line_tax_ids"/>'
                    yield '>'
                    if ((not values.get('hide_prices'))):
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['id'] = 'line_tax_ids'
                        yield '\n                                                    '
                        content = ((values.get('taxes')))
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[5]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="not hide_prices" t-out="taxes" id="line_tax_ids"/>'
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
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Tax 15%')
                            yield '</span>'
                    yield '\n                                                </td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[6]/span[1]' , '<span t-if="not hide_prices and o.company_price_include == \'tax_excluded\'" class="text-nowrap" t-field="line.price_subtotal"/>'
                yield '\n                                                <td name="td_subtotal" class="text-end o_price_total">'
                if ((not values.get('hide_prices') and values['o'].company_price_include == 'tax_excluded')):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'price_subtotal', 'line.price_subtotal', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[6]/span[1]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="not hide_prices and o.company_price_include == \'tax_excluded\'" class="text-nowrap" t-field="line.price_subtotal"/>'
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
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[6]/span[2]' , '<span t-if="not hide_prices and o.company_price_include == \'tax_included\'" class="text-nowrap" t-field="line.price_total"/>'
                yield ''
                if ((not values.get('hide_prices') and values['o'].company_price_include == 'tax_included')):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                    '
                    field_attrs, content, force_display = self._get_field(((values['line'])), 'price_total', 'line.price_total', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[2]/td[6]/span[2]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="not hide_prices and o.company_price_include == \'tax_included\'" class="text-nowrap" t-field="line.price_total"/>'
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
                        yield '31.05'
                        yield '</span>'
                yield '\n                                                </td>'
            else:
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]' , '<t t-elif="line.display_type in (\'line_section\', \'line_subsection\')" t-else-valid="True"/>'
                if ((values['line'].display_type in ('line_section', 'line_subsection'))):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/t[1]' , '<t t-set="section_subtotal" t-value="line.get_section_subtotal()"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['section_subtotal'] = ((values['line'].get_section_subtotal()))
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/t[2]' , '<t t-if="section_subtotal == line.get_section_subtotal() and o.company_price_include == \'tax_included\'"/>'
                    yield '\n                                                '
                    if ((values.get('section_subtotal') == values['line'].get_section_subtotal() and values['o'].company_price_include == 'tax_included')):
                        attrs = values['__qweb_attrs__'] = {}
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/t[2]/t' , '<t t-set="section_subtotal" t-value="line.get_section_total()"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield ''
                        values['section_subtotal'] = ((values['line'].get_section_total()))
                        yield ''
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[1]' , '<td name="line_name_td" t-att-colspan="(1 if is_product else line_colspan)" t-attf-class="{{\'d-none d-md-table-cell\' if report_type == \'html\' else \'\'}} {{padding_class}}"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'line_name_td'
                    attrs['colspan'] = (((1 if values.get('is_product') else values.get('line_colspan'))))
                    attrs['class'] = '%s %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))), self._compile_to_str(((values.get('padding_class')))),)
                    yield '\n                                                \n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[1]/span' , '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
                    yield '>'
                    if ((values['line'].name)):
                        values['__qweb_options__'] = (({'widget': 'text'}))
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['dir'] = 'auto'
                        yield '\n                                                    '
                        field_attrs, content, force_display = self._get_field(((values['line'])), 'name', 'line.name', 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[1]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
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
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'A section title')
                            yield '</span>'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/t[3]' , '<t t-if="o.company_id.has_position_column"/>'
                    yield '\n                                                </td>'
                    if ((values['o'].company_id.has_position_column)):
                        attrs = values['__qweb_attrs__'] = {}
                        yield '\n                    <td></td>'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[2]' , '<td colspan="2" t-attf-class="{{\'d-md-none d-table-cell\' if report_type == \'html\' else \'d-none\'}} {{padding_class}}"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['colspan'] = '2'
                    attrs['class'] = '%s %s' % (self._compile_to_str((('d-md-none d-table-cell' if values.get('report_type') == 'html' else 'd-none'))), self._compile_to_str(((values.get('padding_class')))),)
                    yield '\n                                                \n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[2]/span' , '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
                    yield '>'
                    if ((values['line'].name)):
                        values['__qweb_options__'] = (({'widget': 'text'}))
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['dir'] = 'auto'
                        yield '\n                                                    '
                        field_attrs, content, force_display = self._get_field(((values['line'])), 'name', 'line.name', 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[2]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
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
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'A section title')
                            yield '</span>'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[3]/span' , '<span t-out="section_subtotal" class="text-nowrap" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                </td>\n                                                <td colspan="1" class="text-end o_price_total">\n                                                    '
                    content = ((values.get('section_subtotal')))
                    widget_attrs, content, force_display = self._get_widget(content, 'section_subtotal', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[3]/td[3]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="section_subtotal" class="text-nowrap" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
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
                    yield '\n                                                </td>'
                else:
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[4]' , '<t t-elif="is_note" t-else-valid="True"/>'
                    if ((values.get('is_note'))):
                        attrs = values['__qweb_attrs__'] = {}
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[4]/td/span' , '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
                        yield '\n                                                <td colspan="99">'
                        if ((values['line'].name)):
                            values['__qweb_options__'] = (({'widget': 'text'}))
                            attrs = values['__qweb_attrs__'] = {}
                            attrs['dir'] = 'auto'
                            yield '\n                                                    '
                            field_attrs, content, force_display = self._get_field(((values['line'])), 'name', 'line.name', 'span', values.pop('__qweb_options__', {}), values)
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
                                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[11]/tr/t[4]/td/span'
                                    self.env.context['_qweb_error_path_xml'][2] = '<span t-if="line.name" t-field="line.name" t-options="{\'widget\': \'text\'}" dir="auto"/>'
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
                                yield template_text('account.report_invoice_document@l10n_din5008', lang, 'A note, whose content usually applies to the section or product above.')
                                yield '</span>'
                        yield '\n                                                </td>'
            yield '\n                                        </tr>'
        else:
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]' , '<t t-else="" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[1]' , '<t t-set="grouped_lines" t-value="line._get_child_lines()"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['grouped_lines'] = ((values['line']._get_child_lines()))
            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]' , '<t t-foreach="grouped_lines" t-as="grouped_line"/>'
            yield ''
            template_account_report_invoice_document_t_foreach_9 = ((values.get('grouped_lines'))) or []
            if isinstance(template_account_report_invoice_document_t_foreach_9, Sized):
                values['grouped_line_size'] = template_account_report_invoice_document_size_10 = len(template_account_report_invoice_document_t_foreach_9)
            elif (template_account_report_invoice_document_t_foreach_9).__class__ == int:
                values['grouped_line_size'] = template_account_report_invoice_document_size_10 = template_account_report_invoice_document_t_foreach_9
                template_account_report_invoice_document_t_foreach_9 = range(template_account_report_invoice_document_size_10)
            else:
                template_account_report_invoice_document_size_10 = None
            template_account_report_invoice_document_has_value_11 = False
            if isinstance(template_account_report_invoice_document_t_foreach_9, Mapping):
                template_account_report_invoice_document_t_foreach_9 = template_account_report_invoice_document_t_foreach_9.items()
                template_account_report_invoice_document_has_value_11 = True
            for index, item in enumerate(template_account_report_invoice_document_t_foreach_9):
                values['grouped_line_index'] = index
                if template_account_report_invoice_document_has_value_11:
                    values['grouped_line'], values['grouped_line_value'] = item
                else:
                    values['grouped_line'] = values['grouped_line_value'] = item
                values['grouped_line_first'] = values['grouped_line_index'] == 0
                if template_account_report_invoice_document_size_10 is not None:
                    values['grouped_line_last'] = index + 1 == template_account_report_invoice_document_size_10
                values['grouped_line_odd'] = index % 2
                values['grouped_line_even'] = not values['grouped_line_odd']
                values['grouped_line_parity'] = 'odd' if values['grouped_line_odd'] else 'even'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[1]' , '<t t-if="grouped_line[\'display_type\'] == \'product\' or hide_details"/>'
                yield ''
                if ((values['grouped_line']['display_type'] == 'product' or values.get('hide_details'))):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[1]/t' , '<t t-set="line_colspan" t-value="1"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['line_colspan'] = ((1))
                    yield ''
                else:
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[2]' , '<t t-else="" t-else-valid="True"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[2]/t' , '<t t-set="line_colspan" t-value="3 + (1 if display_discount else 0) + (1 if display_taxes and not grouped_line.get(\'taxes\') else 0)"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['line_colspan'] = ((3 + (1 if values.get('display_discount') else 0) + (1 if values.get('display_taxes') and not values['grouped_line'].get('taxes') else 0)))
                    yield ''
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]' , '<t t-if="hide_prices"/>'
                yield ''
                if ((values.get('hide_prices'))):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[1]' , '<t t-if="grouped_line[\'display_type\'] == \'line_section\'"/>'
                    yield ''
                    if ((values['grouped_line']['display_type'] == 'line_section')):
                        attrs = values['__qweb_attrs__'] = {}
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[1]/t[1]' , '<t t-set="current_section" t-value="grouped_line"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield ''
                        values['current_section'] = ((values.get('grouped_line')))
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[1]/t[2]' , '<t t-set="current_subsection" t-value="None"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield ''
                        values['current_subsection'] = ((None))
                        yield ''
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[2]' , '<t t-if="grouped_line[\'display_type\'] == \'line_subsection\'"/>'
                    yield ''
                    if ((values['grouped_line']['display_type'] == 'line_subsection')):
                        attrs = values['__qweb_attrs__'] = {}
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[2]/t' , '<t t-set="current_subsection" t-value="grouped_line"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield ''
                        values['current_subsection'] = ((values.get('grouped_line')))
                        yield ''
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[3]' , '<t t-set="line_padding" t-value="4 if current_subsection and grouped_line[\'display_type\'] != \'line_subsection\' else                                                             3 if current_section and grouped_line[\'display_type\'] != \'line_section\' else                                                             0"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['line_padding'] = ((4 if values.get('current_subsection') and values['grouped_line']['display_type'] != 'line_subsection' else                                                             3 if values.get('current_section') and values['grouped_line']['display_type'] != 'line_section' else                                                             0))
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/t[3]/t[4]' , '<t t-set="padding_class" t-value="line_padding and (\'px-\' + str(line_padding)) or \'\'"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['padding_class'] = ((values.get('line_padding') and ('px-' + str(values.get('line_padding'))) or ''))
                    yield ''
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr' , '<tr t-att-class="                                                 \'fw-bolder o_line_section\' if grouped_line.get(\'display_type\') == \'line_section\' and not hide_details else                                                 \'fw-bold o_line_subsection\' if grouped_line.get(\'display_type\') == \'line_subsection\' and not hide_details else                                                 \'\'"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = (('fw-bolder o_line_section' if values['grouped_line'].get('display_type') == 'line_section' and not values.get('hide_details') else                                                 'fw-bold o_line_subsection' if values['grouped_line'].get('display_type') == 'line_subsection' and not values.get('hide_details') else                                                 ''))
                yield '\n                                            <tr'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'tr'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[1]' , '<td name="account_invoice_line_name_grouped_desktop" t-att-colspan="line_colspan" t-attf-class="{{\'d-none d-md-table-cell\' if report_type == \'html\' else \'\'}} {{padding_class}}"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'account_invoice_line_name_grouped_desktop'
                attrs['colspan'] = ((values.get('line_colspan')))
                attrs['class'] = '%s %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))), self._compile_to_str(((values.get('padding_class')))),)
                yield '>\n                                                \n                                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[1]/span' , '<span t-out="grouped_line[\'name\']" t-options="{\'widget\': \'text\'}"/>'
                values['__qweb_options__'] = (({'widget': 'text'}))
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                                                    '
                content = ((values['grouped_line']['name']))
                widget_attrs, content, force_display = self._get_widget(content, "grouped_line['name']", 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="grouped_line[\'name\']" t-options="{\'widget\': \'text\'}"/>'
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
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Group 1')
                    yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[2]' , '<td t-if="o.company_id.has_position_column"/>'
                yield '\n                                                </td>'
                if ((values['o'].company_id.has_position_column)):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '></td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[3]' , '<td name="account_invoice_line_name_grouped" t-att-colspan="2 if grouped_line[\'display_type\'] != \'product\' else 1" t-attf-class="{{\'d-md-none d-table-cell\' if report_type == \'html\' else \'d-none\'}} {{padding_class}}"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['name'] = 'account_invoice_line_name_grouped'
                attrs['colspan'] = ((2 if values['grouped_line']['display_type'] != 'product' else 1))
                attrs['class'] = '%s %s' % (self._compile_to_str((('d-md-none d-table-cell' if values.get('report_type') == 'html' else 'd-none'))), self._compile_to_str(((values.get('padding_class')))),)
                yield '\n                                                \n                                                <td'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'td'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[3]/span' , '<span t-out="grouped_line[\'name\']" t-options="{\'widget\': \'text\'}"/>'
                values['__qweb_options__'] = (({'widget': 'text'}))
                attrs = values['__qweb_attrs__'] = {}
                yield '>\n                                                    '
                content = ((values['grouped_line']['name']))
                widget_attrs, content, force_display = self._get_widget(content, "grouped_line['name']", 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[3]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="grouped_line[\'name\']" t-options="{\'widget\': \'text\'}"/>'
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
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Group 1')
                    yield '</span>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]' , '<td name="td_quantity_grouped" colspan="1" t-if="hide_details or (hide_prices and grouped_line[\'display_type\'] not in (\'line_section\', \'line_subsection\', \'line_note\'))" class="o_td_quantity text-end"/>'
                yield '\n                                                </td>'
                if ((values.get('hide_details') or (values.get('hide_prices') and values['grouped_line']['display_type'] not in ('line_section', 'line_subsection', 'line_note')))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_quantity_grouped'
                    attrs['colspan'] = '1'
                    attrs['class'] = 'o_td_quantity text-end'
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[1]' , '<div t-if="hide_details"/>'
                    yield '>\n                                                    '
                    if ((values.get('hide_details'))):
                        attrs = values['__qweb_attrs__'] = {}
                        yield '\n                                                    <div'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'div'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[1]/span[2]' , '<span groups="uom.group_uom"/>'
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                                        <span>1.00</span>')
                        if self.env.user.has_groups('uom.group_uom'):
                            attrs = values['__qweb_attrs__'] = {}
                            yield '\n                                                        <span'
                            attrs = values.pop('__qweb_attrs__', None)
                            if attrs:
                                tagName = 'span'
                                attrs = self._post_processing_att(tagName, attrs)
                                for name, value in attrs.items():
                                    if value or isinstance(value, str):
                                        yield f' {escape(str(name))}="{escape(str(value))}"'
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>Units</span>')
                        yield '\n                                                    </div>'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]' , '<div t-if="hide_prices and grouped_line[\'display_type\'] not in (\'line_section\', \'line_subsection\')"/>'
                    yield '\n                                                    '
                    if ((values.get('hide_prices') and values['grouped_line']['display_type'] not in ('line_section', 'line_subsection'))):
                        attrs = values['__qweb_attrs__'] = {}
                        yield '\n                                                    <div'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'div'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/span' , '<span t-out="grouped_line[\'quantity\']" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}"/>'
                        values['__qweb_options__'] = (({'widget': 'float', 'decimal_precision': 'Product Unit'}))
                        attrs = values['__qweb_attrs__'] = {}
                        yield '>\n                                                        '
                        content = ((values['grouped_line']['quantity']))
                        widget_attrs, content, force_display = self._get_widget(content, "grouped_line['quantity']", 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-out="grouped_line[\'quantity\']" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}"/>'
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
                            yield '1.00'
                            yield '</span>'
                        # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t' , '<t t-if="grouped_line.get(\'line_uom\')"/>'
                        yield ''
                        if ((values['grouped_line'].get('line_uom'))):
                            attrs = values['__qweb_attrs__'] = {}
                            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[1]' , '<span t-out="grouped_line[\'line_uom\'].display_name" groups="uom.group_uom"/>'
                            yield ''
                            if self.env.user.has_groups('uom.group_uom'):
                                attrs = values['__qweb_attrs__'] = {}
                                yield '\n                                                            '
                                content = ((values['grouped_line']['line_uom'].display_name))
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
                                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[1]'
                                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="grouped_line[\'line_uom\'].display_name" groups="uom.group_uom"/>'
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
                                    yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Unit')
                                    yield '</span>'
                            # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]' , '<span t-if="grouped_line.get(\'product_uom\') != grouped_line[\'line_uom\']" groups="uom.group_uom" class="text-muted small"/>'
                            yield ''
                            if self.env.user.has_groups('uom.group_uom'):
                                yield ''
                                if ((values['grouped_line'].get('product_uom') != values['grouped_line']['line_uom'])):
                                    attrs = values['__qweb_attrs__'] = {}
                                    attrs['class'] = 'text-muted small'
                                    yield '\n                                                            <span'
                                    attrs = values.pop('__qweb_attrs__', None)
                                    if attrs:
                                        tagName = 'span'
                                        attrs = self._post_processing_att(tagName, attrs)
                                        for name, value in attrs.items():
                                            if value or isinstance(value, str):
                                                yield f' {escape(str(name))}="{escape(str(value))}"'
                                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]/t' , '<t t-set="product_uom_qty" t-value="grouped_line[\'line_uom\']._compute_quantity(grouped_line[\'quantity\'], grouped_line[\'product_uom\'])"/>'
                                    attrs = values['__qweb_attrs__'] = {}
                                    yield '>\n                                                                <br/>'
                                    values['product_uom_qty'] = ((values['grouped_line']['line_uom']._compute_quantity(values['grouped_line']['quantity'], values['grouped_line']['product_uom'])))
                                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]/span[1]' , '<span t-out="product_uom_qty" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}" data-oe-demo="3.00"/>'
                                    values['__qweb_options__'] = (({'widget': 'float', 'decimal_precision': 'Product Unit'}))
                                    attrs = values['__qweb_attrs__'] = {}
                                    attrs['data-oe-demo'] = '3.00'
                                    yield '\n                                                                '
                                    content = ((values.get('product_uom_qty')))
                                    widget_attrs, content, force_display = self._get_widget(content, 'product_uom_qty', 'span', values.pop('__qweb_options__', {}), values)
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
                                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]/span[1]'
                                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="product_uom_qty" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Unit\'}" data-oe-demo="3.00"/>'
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
                                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]/span[2]' , '<span t-out="grouped_line[\'product_uom\'].display_name" data-oe-demo="units"/>'
                                    attrs = values['__qweb_attrs__'] = {}
                                    attrs['data-oe-demo'] = 'units'
                                    yield ' '
                                    content = ((values['grouped_line']['product_uom'].display_name))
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
                                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[4]/div[2]/t/span[2]/span[2]'
                                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="grouped_line[\'product_uom\'].display_name" data-oe-demo="units"/>'
                                            yield content
                                        else:
                                            yield str(escape(content))
                                        yield '</span>'
                                    yield '\n                                                            </span>'
                            yield ''
                        yield '\n                                                    </div>'
                    yield '\n                                                </td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[5]' , '<td name="td_price_unit_grouped" t-if="hide_details or grouped_line[\'display_type\'] not in (\'line_section\', \'line_subsection\')" colspan="1" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
                yield ''
                if ((values.get('hide_details') or values['grouped_line']['display_type'] not in ('line_section', 'line_subsection'))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_price_unit_grouped'
                    attrs['colspan'] = '1'
                    attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[5]/span' , '<span t-if="not hide_prices" t-out="grouped_line[\'price_subtotal\']" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Price\'}" class="text-nowrap"/>'
                    yield '>'
                    if ((not values.get('hide_prices'))):
                        values['__qweb_options__'] = (({'widget': 'float', 'decimal_precision': 'Product Price'}))
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['class'] = 'text-nowrap'
                        yield '\n                                                    '
                        content = ((values['grouped_line']['price_subtotal']))
                        widget_attrs, content, force_display = self._get_widget(content, "grouped_line['price_subtotal']", 'span', values.pop('__qweb_options__', {}), values)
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[5]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="not hide_prices" t-out="grouped_line[\'price_subtotal\']" t-options="{\'widget\': \'float\', \'decimal_precision\': \'Product Price\'}" class="text-nowrap"/>'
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
                            yield '9.00'
                            yield '</span>'
                    yield '\n                                                </td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[6]' , '<td name="td_discount_grouped" t-if="display_discount and (hide_details or grouped_line[\'display_type\'] == \'product\')" colspan="1" t-attf-class="text-end {{ \'d-none d-md-table-cell\' if report_type == \'html\' else \'\' }}"/>'
                yield ''
                if ((values.get('display_discount') and (values.get('hide_details') or values['grouped_line']['display_type'] == 'product'))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_discount_grouped'
                    attrs['colspan'] = '1'
                    attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '></td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[7]' , '<td name="td_taxes_grouped" colspan="1" t-if="display_taxes and (hide_details or grouped_line[\'display_type\'] == \'product\' or grouped_line.get(\'taxes\'))" t-attf-class="text-end {{\'d-none d-md-table-cell\' if report_type == \'html\' else \'\'}}"/>'
                yield ''
                if ((values.get('display_taxes') and (values.get('hide_details') or values['grouped_line']['display_type'] == 'product' or values['grouped_line'].get('taxes')))):
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['name'] = 'td_taxes_grouped'
                    attrs['colspan'] = '1'
                    attrs['class'] = 'text-end %s' % (self._compile_to_str((('d-none d-md-table-cell' if values.get('report_type') == 'html' else ''))),)
                    yield '\n                                                <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[7]/span' , '<span t-if="grouped_line.get(\'taxes\')" t-out="\',\'.join(grouped_line[\'taxes\'])" id="grouped_line_tax_ids"/>'
                    yield '>'
                    if ((values['grouped_line'].get('taxes'))):
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['id'] = 'grouped_line_tax_ids'
                        yield '\n                                                    '
                        content = ((','.join(values['grouped_line']['taxes'])))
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
                                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[7]/span'
                                self.env.context['_qweb_error_path_xml'][2] = '<span t-if="grouped_line.get(\'taxes\')" t-out="\',\'.join(grouped_line[\'taxes\'])" id="grouped_line_tax_ids"/>'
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
                            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Tax 15%')
                            yield '</span>'
                    yield '\n                                                </td>'
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[8]/span[1]' , '<span t-if="(grouped_line.get(\'display_type\') == \'line_section\' or (not hide_prices and grouped_line.get(\'display_type\') == \'line_subsection\') or hide_details) and o.company_price_include == \'tax_excluded\'" class="text-nowrap" t-out="grouped_line[\'price_subtotal\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
                yield '\n                                                <td name="td_subtotal_grouped" colspan="1" class="text-end o_price_total">'
                if (((values['grouped_line'].get('display_type') == 'line_section' or (not values.get('hide_prices') and values['grouped_line'].get('display_type') == 'line_subsection') or values.get('hide_details')) and values['o'].company_price_include == 'tax_excluded')):
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                    '
                    content = ((values['grouped_line']['price_subtotal']))
                    widget_attrs, content, force_display = self._get_widget(content, "grouped_line['price_subtotal']", 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[8]/span[1]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="(grouped_line.get(\'display_type\') == \'line_section\' or (not hide_prices and grouped_line.get(\'display_type\') == \'line_subsection\') or hide_details) and o.company_price_include == \'tax_excluded\'" class="text-nowrap" t-out="grouped_line[\'price_subtotal\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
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
                # element: '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[8]/span[2]' , '<span t-if="(grouped_line.get(\'display_type\') == \'line_section\' or (not hide_prices and grouped_line.get(\'display_type\') == \'line_subsection\') or hide_details) and o.company_price_include == \'tax_included\'" class="text-nowrap" t-out="grouped_line[\'price_total\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
                yield ''
                if (((values['grouped_line'].get('display_type') == 'line_section' or (not values.get('hide_prices') and values['grouped_line'].get('display_type') == 'line_subsection') or values.get('hide_details')) and values['o'].company_price_include == 'tax_included')):
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-nowrap'
                    yield '\n                                                    '
                    content = ((values['grouped_line']['price_total']))
                    widget_attrs, content, force_display = self._get_widget(content, "grouped_line['price_total']", 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/table/tbody/t[5]/t[12]/t[2]/tr/td[8]/span[2]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-if="(grouped_line.get(\'display_type\') == \'line_section\' or (not hide_prices and grouped_line.get(\'display_type\') == \'line_subsection\') or hide_details) and o.company_price_include == \'tax_included\'" class="text-nowrap" t-out="grouped_line[\'price_total\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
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
                        yield '31.05'
                        yield '</span>'
                yield '\n                                                </td>\n                                            </tr>'
            yield ''
        yield ''
    # element: '/t/t/div[2]/div/div[4]/div[1]' , '<div id="right-elements" t-attf-class="#{\'col-5 mt-5\' if report_type == \'pdf\' else \'col-12 col-md-5\'} ms-5 d-inline-block float-end"/>'
    attrs = values['__qweb_attrs__'] = {}
    attrs['id'] = 'right-elements'
    attrs['class'] = '%s ms-5 d-inline-block float-end' % (self._compile_to_str((('col-5 mt-5' if values.get('report_type') == 'pdf' else 'col-12 col-md-5'))),)
    yield '\n                            </tbody>\n                        </table>\n                        <div class="overflow-hidden">\n                            <div'
    attrs = values.pop('__qweb_attrs__', None)
    if attrs:
        tagName = 'div'
        attrs = self._post_processing_att(tagName, attrs)
        for name, value in attrs.items():
            if value or isinstance(value, str):
                yield f' {escape(str(name))}="{escape(str(value))}"'
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]' , '<t t-if="o.tax_totals" t-call="account.document_tax_totals"/>'
    yield '>\n                                <div id="total" class="clearfix row">\n                                    <div class="ms-auto">\n                                        <table class="o_total_table table table-borderless avoid-page-break-inside">\n\n                                            '
    if ((values['o'].tax_totals)):
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_call_15', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]', '<t t-if="o.tax_totals" t-call="account.document_tax_totals"/>')))
        t_call_values = { 0: qwebContent}
        str(qwebContent)
        new_values = {k: v for k, v in t_call_content_values.items() if k != 0 and k != '__qweb_attrs__' and values.get(k) is not v}
        t_call_values.update(new_values)
        template = 'account.document_tax_totals'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[1]', '<t t-if="o.tax_totals" t-call="account.document_tax_totals"/>'))
        attrs = values['__qweb_attrs__'] = {}
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]' , '<t t-if="print_with_payments"/>'
    yield '\n\n                                            '
    if ((values.get('print_with_payments'))):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t' , '<t t-if="o.payment_state != \'invoicing_legacy\'"/>'
        yield ''
        if ((values['o'].payment_state != 'invoicing_legacy')):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[1]' , '<t t-set="payments_vals" t-value="o.sudo().invoice_payments_widget and o.sudo().invoice_payments_widget[\'content\'] or []"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield ''
            values['payments_vals'] = ((values['o'].sudo().invoice_payments_widget and values['o'].sudo().invoice_payments_widget['content'] or []))
            # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]' , '<t t-foreach="payments_vals" t-as="payment_vals"/>'
            yield ''
            template_account_report_invoice_document_t_foreach_16 = ((values.get('payments_vals'))) or []
            if isinstance(template_account_report_invoice_document_t_foreach_16, Sized):
                values['payment_vals_size'] = template_account_report_invoice_document_size_17 = len(template_account_report_invoice_document_t_foreach_16)
            elif (template_account_report_invoice_document_t_foreach_16).__class__ == int:
                values['payment_vals_size'] = template_account_report_invoice_document_size_17 = template_account_report_invoice_document_t_foreach_16
                template_account_report_invoice_document_t_foreach_16 = range(template_account_report_invoice_document_size_17)
            else:
                template_account_report_invoice_document_size_17 = None
            template_account_report_invoice_document_has_value_18 = False
            if isinstance(template_account_report_invoice_document_t_foreach_16, Mapping):
                template_account_report_invoice_document_t_foreach_16 = template_account_report_invoice_document_t_foreach_16.items()
                template_account_report_invoice_document_has_value_18 = True
            for index, item in enumerate(template_account_report_invoice_document_t_foreach_16):
                values['payment_vals_index'] = index
                if template_account_report_invoice_document_has_value_18:
                    values['payment_vals'], values['payment_vals_value'] = item
                else:
                    values['payment_vals'] = values['payment_vals_value'] = item
                values['payment_vals_first'] = values['payment_vals_index'] == 0
                if template_account_report_invoice_document_size_17 is not None:
                    values['payment_vals_last'] = index + 1 == template_account_report_invoice_document_size_17
                values['payment_vals_odd'] = index % 2
                values['payment_vals_even'] = not values['payment_vals_odd']
                values['payment_vals_parity'] = 'odd' if values['payment_vals_odd'] else 'even'
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr' , '<tr t-if="payment_vals[\'is_exchange\'] == 0"/>'
                yield ''
                if ((values['payment_vals']['is_exchange'] == 0)):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                                        <tr'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'tr'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[1]/i/t[1]' , '<t t-if="payment_vals[\'is_refund\']"/>'
                    yield '>\n                                                            <td>\n                                                                <i class="oe_form_field text-end oe_payment_label">'
                    if ((values['payment_vals']['is_refund'])):
                        attrs = values['__qweb_attrs__'] = {}
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                                                    Reversed on ')
                    else:
                        # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[1]/i/t[2]' , '<t t-else="" t-else-valid="True"/>'
                        attrs = values['__qweb_attrs__'] = {}
                        yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                                                    Paid on ')
                    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[1]/i/t[3]' , '<t t-out="payment_vals[\'date\']" t-options="{&quot;widget&quot;: &quot;date&quot;}"/>'
                    values['__qweb_options__'] = (({"widget": "date"}))
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                                                    '
                    content = ((values['payment_vals']['date']))
                    widget_attrs, content, force_display = self._get_widget(content, "payment_vals['date']", 't', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = widget_attrs
                    else:
                        values['__qweb_attrs__'].update(widget_attrs)
                    content = self._compile_to_str(content)
                    if content is not None and content is not False:
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[1]/i/t[3]'
                            self.env.context['_qweb_error_path_xml'][2] = '<t t-out="payment_vals[\'date\']" t-options="{&quot;widget&quot;: &quot;date&quot;}"/>'
                            yield content
                        else:
                            yield str(escape(content))
                    else:
                        yield '2021-09-19'
                    # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[2]/span' , '<span t-out="payment_vals[\'amount\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                                                </i>\n                                                            </td>\n                                                            <td class="text-end">\n                                                                '
                    content = ((values['payment_vals']['amount']))
                    widget_attrs, content, force_display = self._get_widget(content, "payment_vals['amount']", 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[2]/tr/td[2]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="payment_vals[\'amount\']" t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}"/>'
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
                        yield '20.00'
                        yield '</span>'
                    yield '\n                                                            </td>\n                                                        </tr>'
                yield ''
            # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[3]' , '<t t-if="len(payments_vals) &gt; 0"/>'
            yield ''
            if ((len(values.get('payments_vals')) > 0)):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[3]/tr/td[2]/span' , '<span t-field="o.amount_residual"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                                        <tr class="fw-bold">\n                                                            <td>Amount Due</td>\n                                                            <td class="text-end">\n                                                                ')
                field_attrs, content, force_display = self._get_field(((values['o'])), 'amount_residual', 'o.amount_residual', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[1]/div[1]/div/table/t[2]/t/t[3]/tr/td[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.amount_residual"/>'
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
                    yield '11.05'
                    yield '</span>'
                yield '\n                                                            </td>\n                                                        </tr>'
            yield ''
        yield ''
    # element: '/t/t/div[2]/div/div[4]/div[1]/div[2]/p' , '<p class="text-end lh-sm" t-if="o.company_id.display_invoice_amount_total_words"/>'
    yield '\n                                        </table>\n                                    </div>\n                                </div>\n                                <div class="mb-2">'
    if ((values['o'].company_id.display_invoice_amount_total_words)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'text-end lh-sm'
        yield '\n                                    <p'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'p'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[1]/div[2]/p/small/span' , '<span t-field="o.amount_total_words"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                        Total amount in words: <br/>\n                                        <small class="text-muted lh-sm">')
        field_attrs, content, force_display = self._get_field(((values['o'])), 'amount_total_words', 'o.amount_total_words', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[1]/div[2]/p/small/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.amount_total_words"/>'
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
            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Thirty one dollar and Five cents')
            yield '</span>'
        yield '</small>\n                                    </p>'
    # element: '/t/t/div[2]/div/div[4]/div[1]/t[1]' , '<t t-if="o.tax_totals and o.tax_totals.get(\'display_in_company_currency\')"/>'
    yield '\n                                </div>\n\n                                '
    if ((values['o'].tax_totals and values['o'].tax_totals.get('display_in_company_currency'))):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/div[4]/div[1]/t[1]/t[1]' , '<t t-set="tax_totals" t-value="o.tax_totals"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['tax_totals'] = ((values['o'].tax_totals))
        # element: '/t/t/div[2]/div/div[4]/div[1]/t[1]/t[2]' , '<t t-call="account.document_tax_totals_company_currency_template"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_values = { 0: '' }
        template = 'account.document_tax_totals_company_currency_template'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t/div[2]/div/div[4]/div[1]/t[1]/t[2]', '<t t-call="account.document_tax_totals_company_currency_template"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
    else:
        # element: '/t/t/div[2]/div/div[4]/div[1]/t[2]' , '<t t-else="" t-else-valid="True"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                                    <div class="oe_structure"></div>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[1]/p' , '<p t-if="not is_html_empty(o.fiscal_position_id.note)" name="note" class="mb-2"/>'
    yield '\n                            </div>\n                <hr class="w-100 border-0"/>\n                            <div id="payment_term" class="clearfix mt-3">\n                                <div class="justify-text">'
    if ((not values['is_html_empty'](values['o'].fiscal_position_id.note))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'note'
        attrs['class'] = 'mb-2'
        yield '\n                                    <p'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'p'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[1]/p/span' , '<span t-field="o.fiscal_position_id.note"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n                                        '
        field_attrs, content, force_display = self._get_field(((values['o'].fiscal_position_id)), 'note', 'o.fiscal_position_id.note', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[1]/p/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.fiscal_position_id.note"/>'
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
        yield '\n                                    </p>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[2]/p' , '<p t-if="not is_html_empty(o.taxes_legal_notes)" name="taxes_legal_notes" class="mb-2"/>'
    yield '\n                                </div>\n                                <div class="justify-text">'
    if ((not values['is_html_empty'](values['o'].taxes_legal_notes))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'taxes_legal_notes'
        attrs['class'] = 'mb-2'
        yield '\n                                    <p'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'p'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[2]/p/span' , '<span t-field="o.taxes_legal_notes"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n                                        '
        field_attrs, content, force_display = self._get_field(((values['o'])), 'taxes_legal_notes', 'o.taxes_legal_notes', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[2]/p/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.taxes_legal_notes"/>'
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
        yield '\n                                    </p>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/t[1]' , '<t t-set="payment_term_details" t-value="o.payment_term_details"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n                                </div>'
    values['payment_term_details'] = ((values['o'].payment_term_details))
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/span' , '<span id="payment_terms_note_id" t-if="o.invoice_payment_term_id.note" t-field="o.invoice_payment_term_id.note" name="payment_term"/>'
    yield '\n                                <div class="mb-3">'
    if ((values['o'].invoice_payment_term_id.note)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'payment_terms_note_id'
        attrs['name'] = 'payment_term'
        yield '\n                                    '
        field_attrs, content, force_display = self._get_field(((values['o'].invoice_payment_term_id)), 'note', 'o.invoice_payment_term_id.note', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span id="payment_terms_note_id" t-if="o.invoice_payment_term_id.note" t-field="o.invoice_payment_term_id.note" name="payment_term"/>'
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
            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'Payment within 30 calendar day')
            yield '</span>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t' , '<t t-if="o.invoice_payment_term_id.display_on_invoice and payment_term_details"/>'
    yield '<br/>'
    if ((values['o'].invoice_payment_term_id.display_on_invoice and values.get('payment_term_details'))):
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div' , '<div t-if="o.show_payment_term_details" id="total_payment_term_details_table" class="row"/>'
        yield ''
        if ((values['o'].show_payment_term_details)):
            attrs = values['__qweb_attrs__'] = {}
            attrs['id'] = 'total_payment_term_details_table'
            attrs['class'] = 'row'
            yield '\n                                        <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div' , '<div t-attf-class="#{\'col-10\' if report_type != \'html\' else \'col-sm-10 col-md-9\'}"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = '%s' % (self._compile_to_str((('col-10' if values.get('report_type') != 'html' else 'col-sm-10 col-md-9'))),)
            yield '>\n                                            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[1]' , '<t t-if="o._is_eligible_for_early_payment_discount(o.currency_id,o.invoice_date)"/>'
            yield '>'
            if ((values['o']._is_eligible_for_early_payment_discount(values['o'].currency_id,values['o'].invoice_date))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[1]/div/span[1]' , '<span t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}" t-out="o.invoice_payment_term_id._get_amount_due_after_discount(o.amount_total, o.amount_tax)"/>'
                values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                                    \n                                                    <table class="d-none"><tbody><tr><td></td></tr></tbody></table>\n                                                    <div id="early_payment_discount">\n                                                        '
                content = ((values['o'].invoice_payment_term_id._get_amount_due_after_discount(values['o'].amount_total, values['o'].amount_tax)))
                widget_attrs, content, force_display = self._get_widget(content, 'o.invoice_payment_term_id._get_amount_due_after_discount(o.amount_total, o.amount_tax)', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[1]/div/span[1]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}" t-out="o.invoice_payment_term_id._get_amount_due_after_discount(o.amount_total, o.amount_tax)"/>'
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
                    yield '30.00'
                    yield '</span>'
                # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[1]/div/span[2]' , '<span t-out="o.invoice_payment_term_id._get_last_discount_date_formatted(o.invoice_date)"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_invoice_document@l10n_din5008', lang, ' due if paid before\n                                                        ')
                content = ((values['o'].invoice_payment_term_id._get_last_discount_date_formatted(values['o'].invoice_date)))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[1]/div/span[2]'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-out="o.invoice_payment_term_id._get_last_discount_date_formatted(o.invoice_date)"/>'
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
                    yield '2024-01-01'
                    yield '</span>'
                yield '\n                                                    </div>'
            # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]' , '<t t-if="len(payment_term_details) &gt; 1" t-foreach="payment_term_details" t-as="term"/>'
            yield ''
            template_account_report_invoice_document_t_foreach_19 = ((values.get('payment_term_details'))) or []
            if isinstance(template_account_report_invoice_document_t_foreach_19, Sized):
                values['term_size'] = template_account_report_invoice_document_size_20 = len(template_account_report_invoice_document_t_foreach_19)
            elif (template_account_report_invoice_document_t_foreach_19).__class__ == int:
                values['term_size'] = template_account_report_invoice_document_size_20 = template_account_report_invoice_document_t_foreach_19
                template_account_report_invoice_document_t_foreach_19 = range(template_account_report_invoice_document_size_20)
            else:
                template_account_report_invoice_document_size_20 = None
            template_account_report_invoice_document_has_value_21 = False
            if isinstance(template_account_report_invoice_document_t_foreach_19, Mapping):
                template_account_report_invoice_document_t_foreach_19 = template_account_report_invoice_document_t_foreach_19.items()
                template_account_report_invoice_document_has_value_21 = True
            for index, item in enumerate(template_account_report_invoice_document_t_foreach_19):
                values['term_index'] = index
                if template_account_report_invoice_document_has_value_21:
                    values['term'], values['term_value'] = item
                else:
                    values['term'] = values['term_value'] = item
                values['term_first'] = values['term_index'] == 0
                if template_account_report_invoice_document_size_20 is not None:
                    values['term_last'] = index + 1 == template_account_report_invoice_document_size_20
                values['term_odd'] = index % 2
                values['term_even'] = not values['term_odd']
                values['term_parity'] = 'odd' if values['term_odd'] else 'even'
                if ((len(values.get('payment_term_details')) > 1)):
                    attrs = values['__qweb_attrs__'] = {}
                    # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/span[1]' , '<span t-out="term_index + 1"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                                    <div>\n                                                        '
                    content = ((values.get('term_index') + 1))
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/span[1]'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="term_index + 1"/>'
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
                        yield '1'
                        yield '</span>'
                    # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/t[1]' , '<t t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}" t-out="term.get(\'amount\')" class="text-end"/>'
                    values['__qweb_options__'] = (({"widget": "monetary", "display_currency": values['o'].currency_id}))
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-end'
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, ' - Installment of\n                                                        ')
                    content = ((values['term'].get('amount')))
                    widget_attrs, content, force_display = self._get_widget(content, "term.get('amount')", 't', values.pop('__qweb_options__', {}), values)
                    if values.get('__qweb_attrs__') is None:
                        values['__qweb_attrs__'] = widget_attrs
                    else:
                        values['__qweb_attrs__'].update(widget_attrs)
                    content = self._compile_to_str(content)
                    if content is not None and content is not False:
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/t[1]'
                            self.env.context['_qweb_error_path_xml'][2] = '<t t-options="{&quot;widget&quot;: &quot;monetary&quot;, &quot;display_currency&quot;: o.currency_id}" t-out="term.get(\'amount\')" class="text-end"/>'
                            yield content
                        else:
                            yield str(escape(content))
                    else:
                        yield '31.05'
                    # element: '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/t[2]' , '<t t-out="term.get(\'date\')" class="text-start"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['class'] = 'text-start'
                    yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                                        <span> due on </span>\n                                                        ')
                    content = ((values['term'].get('date')))
                    if content is not None and content is not False:
                        if isinstance(content, QwebContent):
                            self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[3]/t/div/div/t[2]/div/t[2]'
                            self.env.context['_qweb_error_path_xml'][2] = '<t t-out="term.get(\'date\')" class="text-start"/>'
                            yield content
                        else:
                            yield str(escape(content))
                    else:
                        yield '2024-01-01'
                    yield '\n                                                    </div>'
            yield '\n                                            </div>\n                                        </div>'
        yield ''
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[4]' , '<div class="mb-3" t-if="o.move_type in (\'out_invoice\', \'in_refund\') and o.payment_reference"/>'
    yield '\n                                </div>'
    if ((values['o'].move_type in ('out_invoice', 'in_refund') and values['o'].payment_reference)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'mb-3'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[4]/p/span' , '<span class="fw-bold" t-field="o.payment_reference"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'fw-bold'
        yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                    <p name="payment_communication">\n                                        Payment Communication: ')
        field_attrs, content, force_display = self._get_field(((values['o'])), 'payment_reference', 'o.payment_reference', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[4]/p/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span class="fw-bold" t-field="o.payment_reference"/>'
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
            yield template_text('account.report_invoice_document@l10n_din5008', lang, 'INV/2023/00001')
            yield '</span>'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[4]/p/t' , '<t t-if="o.partner_bank_id"/>'
        yield ''
        if ((values['o'].partner_bank_id)):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[2]/div/div[4]/div[2]/div[4]/p/t/span' , '<span t-field="o.partner_bank_id" class="fw-bold"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'fw-bold'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '\n                                            <br/> on this account: ')
            field_attrs, content, force_display = self._get_field(((values['o'])), 'partner_bank_id', 'o.partner_bank_id', 'span', values.pop('__qweb_options__', {}), values)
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[4]/p/t/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.partner_bank_id" class="fw-bold"/>'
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
        yield '\n                                    </p>\n                                </div>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/t[2]' , '<t t-set="show_qr" t-value="o.display_qr_code and o.amount_residual"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['show_qr'] = ((values['o'].display_qr_code and values['o'].amount_residual))
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[5]' , '<div t-if="not show_qr" name="qr_code_placeholder" class="oe_structure"/>'
    yield ''
    if ((not values.get('show_qr'))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'qr_code_placeholder'
        attrs['class'] = 'oe_structure'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield '></div>'
    else:
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[6]' , '<div id="qrcode" class="d-flex mb-3 avoid-page-break-inside" t-else="" t-else-valid="True"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'qrcode'
        attrs['class'] = 'd-flex mb-3 avoid-page-break-inside'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[6]/div[1]/t' , '<t t-set="qr_code_url" t-value="o._generate_qr_code(silent_errors=True)"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n                                    <div class="qrcode me-3" id="qrcode_image">'
        values['qr_code_url'] = ((values['o']._generate_qr_code(silent_errors=True)))
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[6]/div[1]/p' , '<p t-if="qr_code_url" class="position-relative mb-0"/>'
        yield ''
        if ((values.get('qr_code_url'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'position-relative mb-0'
            yield '\n                                        <p'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'p'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/t/div[2]/div/div[4]/div[2]/div[6]/div[1]/p/img[1]' , '<img t-att-src="qr_code_url"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['src'] = ((values.get('qr_code_url')))
            yield '>\n                                            <img'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'img'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '/>\n                                            <img src="/account/static/src/img/Odoo_logo_O.svg" id="qrcode_odoo_logo" class="top-50 start-50 position-absolute bg-white border border-3 rounded-circle"/>\n                                        </p>'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[6]/div[2]' , '<div class="d-inline text-muted lh-sm fst-italic" id="qrcode_info" t-if="qr_code_url"/>'
        yield '\n                                    </div>'
        if ((values.get('qr_code_url'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-inline text-muted lh-sm fst-italic'
            attrs['id'] = 'qrcode_info'
            yield '\n                                    <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                        <p>Scan this QR Code with<br/>your banking application</p>\n                                    </div>')
        yield '\n                                </div>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/t[3]' , '<t t-set="show_link_qr" t-value="o.display_link_qr_code and o.amount_residual"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['show_link_qr'] = ((values['o'].display_link_qr_code and values['o'].amount_residual))
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[7]' , '<div t-if="show_link_qr" id="payment_link_qrcode" class="d-flex mb-3 avoid-page-break-inside"/>'
    yield ''
    if ((values.get('show_link_qr'))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['id'] = 'payment_link_qrcode'
        attrs['class'] = 'd-flex mb-3 avoid-page-break-inside'
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[7]/t' , '<t t-set="portal_qr_code" t-value="o._generate_portal_payment_qr()"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>'
        values['portal_qr_code'] = ((values['o']._generate_portal_payment_qr()))
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[7]/div[1]/a' , '<a t-att-href="o._get_portal_payment_link()" target="_blank" class="top-0 start-0 position-absolute w-100 h-100 z-1"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['target'] = '_blank'
        attrs['class'] = 'top-0 start-0 position-absolute w-100 h-100 z-1'
        attrs['href'] = ((values['o']._get_portal_payment_link()))
        yield '\n                                    <div class="qrcode me-3 position-relative" id="qrcode_image">\n                                        <a'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'a'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[7]/div[1]/p/img[1]' , '<img t-att-src="portal_qr_code"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['src'] = ((values.get('portal_qr_code')))
        yield '></a>\n                                        <p class="position-relative mb-0">\n                                            <img'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'img'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[7]/div[2]' , '<div class="d-inline lh-sm" id="qrcode_info" t-if="portal_qr_code"/>'
        yield '/>\n                                            <img src="/account/static/src/img/Odoo_logo_O.svg" id="qrcode_odoo_logo" class="top-50 start-50 position-absolute bg-white border border-3 rounded-circle"/>\n                                        </p>\n                                    </div>'
        if ((values.get('portal_qr_code'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-inline lh-sm'
            attrs['id'] = 'qrcode_info'
            yield '\n                                    <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield template_text('account.report_invoice_document@l10n_din5008', lang, '>\n                                        <p class="fw-bold mb-0">PAY IN A FLASH!</p>\n                                        <p class="text-muted fst-italic">Scan the QR code<br/>or click to pay online</p>\n                                    </div>')
        yield '\n                                </div>'
    # element: '/t/t/div[2]/div/div[4]/div[2]/div[8]' , '<div class="text-muted mb-3" t-attf-style="#{\'text-align:justify;text-justify:inter-word;\' if o.company_id.terms_type != \'html\' else \'\'}" t-if="not is_html_empty(o.narration)" name="comment"/>'
    yield '\n                                '
    if ((not values['is_html_empty'](values['o'].narration))):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'text-muted mb-3'
        attrs['name'] = 'comment'
        attrs['style'] = '%s' % (self._compile_to_str((('text-align:justify;text-justify:inter-word;' if values['o'].company_id.terms_type != 'html' else ''))),)
        yield '\n                                <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[2]/div/div[4]/div[2]/div[8]/span' , '<span t-field="o.narration"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>\n                                    '
        field_attrs, content, force_display = self._get_field(((values['o'])), 'narration', 'o.narration', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[2]/div/div[4]/div[2]/div[8]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.narration"/>'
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
        yield '\n                                </div>'
    yield '\n                                <div class="oe_structure"></div>\n                            </div>\n                        </div>\n                    </div>\n                </div>\n            '
def template_account_report_invoice_document_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t' , '<t t-call="web.external_layout"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_invoice_document', 'template_account_report_invoice_document_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t', '<t t-call="web.external_layout"/>')))
        t_call_values = { 0: qwebContent}
        str(qwebContent)
        new_values = {k: v for k, v in t_call_content_values.items() if k != 0 and k != '__qweb_attrs__' and values.get(k) is not v}
        t_call_values.update(new_values)
        template = 'web.external_layout'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t', '<t t-call="web.external_layout"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
def template_account_report_invoice_document(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account.report_invoice_document'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account.report_invoice_document'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account.report_invoice_document'] = code
    yield from template_account_report_invoice_document_content(self, values)
template_functions = {
    'template_account_report_invoice_document_t_set_1': template_account_report_invoice_document_t_set_1,
    'template_account_report_invoice_document_t_set_2': template_account_report_invoice_document_t_set_2,
    'template_account_report_invoice_document_t_set_3': template_account_report_invoice_document_t_set_3,
    'template_account_report_invoice_document_t_set_4': template_account_report_invoice_document_t_set_4,
    'template_account_report_invoice_document_t_set_5': template_account_report_invoice_document_t_set_5,
    'template_account_report_invoice_document_t_set_6': template_account_report_invoice_document_t_set_6,
    'template_account_report_invoice_document_t_set_7': template_account_report_invoice_document_t_set_7,
    'template_account_report_invoice_document_t_set_8': template_account_report_invoice_document_t_set_8,
    'template_account_report_invoice_document_t_call_15': template_account_report_invoice_document_t_call_15,
    'template_account_report_invoice_document_t_call_0': template_account_report_invoice_document_t_call_0,
    'template_account_report_invoice_document_content': template_account_report_invoice_document_content,
    'template_account_report_invoice_document': template_account_report_invoice_document,
}
