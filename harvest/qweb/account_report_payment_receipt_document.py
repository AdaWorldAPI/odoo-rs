# account.report_payment_receipt_document, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'account.report_payment_receipt_document',
    'ref_name': 'account.report_payment_receipt_document',
    'snippet_lang': False}
code = None
def template_account_report_payment_receipt_document_t_call_0(self, values):
    lang = self.env.context['__qweb_loaded_options']['account.report_payment_receipt_document']['lang']
    # element: '/t/t' , '<t t-call="web.external_layout"/>'
    # element: '/t/t/t[1]' , '<t t-set="o" t-value="o.with_context(lang=lang)"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['o'] = ((values['o'].with_context(lang=values.get('lang'))))
    # element: '/t/t/t[2]' , '<t t-set="values" t-value="o._get_payment_receipt_report_values()"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ''
    values['values'] = ((values['o']._get_payment_receipt_report_values()))
    # element: '/t/t/div[1]/h3/strong/span[1]' , '<span t-field="o.payment_receipt_title"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield '\n            <div class="page">\n                <h3><strong>'
    field_attrs, content, force_display = self._get_field(((values['o'])), 'payment_receipt_title', 'o.payment_receipt_title', 'span', values.pop('__qweb_options__', {}), values)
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/h3/strong/span[1]'
            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.payment_receipt_title"/>'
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
        yield template_text('account.report_payment_receipt_document', lang, 'Payment Receipt')
        yield '</span>'
    # element: '/t/t/div[1]/h3/strong/span[2]' , '<span t-field="o.name"/>'
    attrs = values['__qweb_attrs__'] = {}
    yield ': '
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
            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/h3/strong/span[2]'
            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.name"/>'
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
        yield template_text('account.report_payment_receipt_document', lang, 'INV0001')
        yield '</span>'
    # element: '/t/t/div[1]/div[1]/div[1]/div' , '<div class="col-6" t-if="o.date"/>'
    yield '</strong></h3>\n\n                <div class="mb-4 mt-3">\n                    <div name="date" class="row">'
    if ((values['o'].date)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'col-6'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/div[1]/div[1]/div/span' , '<span t-field="o.date"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_payment_receipt_document', lang, '>\n                            Payment Date: ')
        field_attrs, content, force_display = self._get_field(((values['o'])), 'date', 'o.date', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/div[1]/div[1]/div/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.date"/>'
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
            yield '2023-01-01'
            yield '</span>'
        yield '\n                        </div>'
    # element: '/t/t/div[1]/div[1]/div[3]/div[1]' , '<div class="col-6" t-if="o.partner_type"/>'
    yield '\n                    </div>\n                    <div class="oe_structure"></div>\n                    <div class="row">'
    if ((values['o'].partner_type)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'col-6'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/div[1]/div[3]/div[1]/t[1]' , '<t t-if="o.partner_type == \'customer\'"/>'
        yield '>'
        if ((values['o'].partner_type == 'customer')):
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_payment_receipt_document', lang, '\n                                Customer:')
        else:
            # element: '/t/t/div[1]/div[1]/div[3]/div[1]/t[2]' , '<t t-else="o.partner_type == \'supplier\'" t-else-valid="True"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield template_text('account.report_payment_receipt_document', lang, '\n                                Vendor:')
        # element: '/t/t/div[1]/div[1]/div[3]/div[1]/span' , '<span t-field="o.partner_id" data-oe-demo="Marc Demo"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['data-oe-demo'] = 'Marc Demo'
        field_attrs, content, force_display = self._get_field(((values['o'])), 'partner_id', 'o.partner_id', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/div[1]/div[3]/div[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.partner_id" data-oe-demo="Marc Demo"/>'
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
        yield '\n                        </div>'
    # element: '/t/t/div[1]/div[1]/div[3]/div[2]' , '<div name="payment_method" t-if="values[\'display_payment_method\'] and o.payment_method_line_id" class="col-6"/>'
    yield ''
    if ((values['values']['display_payment_method'] and values['o'].payment_method_line_id)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'payment_method'
        attrs['class'] = 'col-6'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/div[1]/div[3]/div[2]/span' , '<span t-field="o.payment_method_line_id.name"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_payment_receipt_document', lang, '>\n                            Payment Method: ')
        field_attrs, content, force_display = self._get_field(((values['o'].payment_method_line_id)), 'name', 'o.payment_method_line_id.name', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/div[1]/div[3]/div[2]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.payment_method_line_id.name"/>'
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
            yield template_text('account.report_payment_receipt_document', lang, 'Credit card')
            yield '</span>'
        yield '\n                        </div>'
    # element: '/t/t/div[1]/div[1]/div[5]/div[1]' , '<div class="col-6" t-if="o.amount"/>'
    yield '\n                    </div>\n                    <div class="oe_structure"></div>\n                    <div class="row">'
    if ((values['o'].amount)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'col-6'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/div[1]/div[5]/div[1]/span' , '<span t-field="o.amount" t-options="{\'widget\': \'monetary\', \'display_currency\': o.currency_id}"/>'
        values['__qweb_options__'] = (({'widget': 'monetary', 'display_currency': values['o'].currency_id}))
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_payment_receipt_document', lang, '>\n                            Payment Amount: ')
        field_attrs, content, force_display = self._get_field(((values['o'])), 'amount', 'o.amount', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/div[1]/div[5]/div[1]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.amount" t-options="{\'widget\': \'monetary\', \'display_currency\': o.currency_id}"/>'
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
            yield template_text('account.report_payment_receipt_document', lang, '50 USD')
            yield '</span>'
        yield '\n                         </div>'
    # element: '/t/t/div[1]/div[1]/div[5]/div[2]' , '<div class="col-6" t-if="o.memo"/>'
    yield ''
    if ((values['o'].memo)):
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'col-6'
        yield '\n                        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/div[1]/div[5]/div[2]/span' , '<span t-field="o.memo"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account.report_payment_receipt_document', lang, '>\n                            Memo: ')
        field_attrs, content, force_display = self._get_field(((values['o'])), 'memo', 'o.memo', 'span', values.pop('__qweb_options__', {}), values)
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
                self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/div[1]/div[5]/div[2]/span'
                self.env.context['_qweb_error_path_xml'][2] = '<span t-field="o.memo"/>'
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
            yield template_text('account.report_payment_receipt_document', lang, 'Sample Memo')
            yield '</span>'
        yield '\n                         </div>'
    # element: '/t/t/div[1]/table' , '<table name="invoices" t-if="values[\'display_invoices\']" class="table table-borderless"/>'
    yield '\n                    </div>\n                </div>\n\n                <div class="oe_structure"></div>'
    if ((values['values']['display_invoices'])):
        attrs = values['__qweb_attrs__'] = {}
        attrs['name'] = 'invoices'
        attrs['class'] = 'table table-borderless'
        yield '\n                <table'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'table'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/t/div[1]/table/t[1]' , '<t t-set="invoices" t-value="o.reconciled_invoice_ids or o.reconciled_bill_ids"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>'
        values['invoices'] = ((values['o'].reconciled_invoice_ids or values['o'].reconciled_bill_ids))
        # element: '/t/t/div[1]/table/t[2]' , '<t t-foreach="invoices" t-as="inv"/>'
        yield '\n                    '
        template_account_report_payment_receipt_document_t_foreach_1 = ((values.get('invoices'))) or []
        if isinstance(template_account_report_payment_receipt_document_t_foreach_1, Sized):
            values['inv_size'] = template_account_report_payment_receipt_document_size_2 = len(template_account_report_payment_receipt_document_t_foreach_1)
        elif (template_account_report_payment_receipt_document_t_foreach_1).__class__ == int:
            values['inv_size'] = template_account_report_payment_receipt_document_size_2 = template_account_report_payment_receipt_document_t_foreach_1
            template_account_report_payment_receipt_document_t_foreach_1 = range(template_account_report_payment_receipt_document_size_2)
        else:
            template_account_report_payment_receipt_document_size_2 = None
        template_account_report_payment_receipt_document_has_value_3 = False
        if isinstance(template_account_report_payment_receipt_document_t_foreach_1, Mapping):
            template_account_report_payment_receipt_document_t_foreach_1 = template_account_report_payment_receipt_document_t_foreach_1.items()
            template_account_report_payment_receipt_document_has_value_3 = True
        for index, item in enumerate(template_account_report_payment_receipt_document_t_foreach_1):
            values['inv_index'] = index
            if template_account_report_payment_receipt_document_has_value_3:
                values['inv'], values['inv_value'] = item
            else:
                values['inv'] = values['inv_value'] = item
            values['inv_first'] = values['inv_index'] == 0
            if template_account_report_payment_receipt_document_size_2 is not None:
                values['inv_last'] = index + 1 == template_account_report_payment_receipt_document_size_2
            values['inv_odd'] = index % 2
            values['inv_even'] = not values['inv_odd']
            values['inv_parity'] = 'odd' if values['inv_odd'] else 'even'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[1]/table/t[2]/t' , '<t t-if="any(inv.currency_id != par[2].currency_id for par in inv._get_reconciled_invoices_partials()[0])" t-set="otherCurrency" t-value="True"/>'
            yield ''
            if ((any(values['inv'].currency_id != _arg_par__[2].currency_id for _arg_par__ in values['inv']._get_reconciled_invoices_partials()[0]))):
                attrs = values['__qweb_attrs__'] = {}
                yield ''
                values['otherCurrency'] = ((True))
            yield ''
        # element: '/t/t/div[1]/table/thead/tr/th[4]' , '<th t-if="otherCurrency" class="text-end"/>'
        yield template_text('account.report_payment_receipt_document', lang, '\n                    <thead>\n                        <tr>\n                            <th><span>Invoice Date</span></th>\n                            <th><span>Invoice Number</span></th>\n                            <th><span>Reference</span></th>\n                            ')
        if ((values.get('otherCurrency'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'text-end'
            yield '\n                            <th'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'th'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield template_text('account.report_payment_receipt_document', lang, '><span>Amount In Currency</span></th>')
        # element: '/t/t/div[1]/table/tbody/t' , '<t t-foreach="invoices" t-as="inv"/>'
        yield template_text('account.report_payment_receipt_document', lang, '\n                            <th class="text-end"><span>Amount</span></th>\n                        </tr>\n                    </thead>\n                    <tbody>')
        template_account_report_payment_receipt_document_t_foreach_7 = ((values.get('invoices'))) or []
        if isinstance(template_account_report_payment_receipt_document_t_foreach_7, Sized):
            values['inv_size'] = template_account_report_payment_receipt_document_size_8 = len(template_account_report_payment_receipt_document_t_foreach_7)
        elif (template_account_report_payment_receipt_document_t_foreach_7).__class__ == int:
            values['inv_size'] = template_account_report_payment_receipt_document_size_8 = template_account_report_payment_receipt_document_t_foreach_7
            template_account_report_payment_receipt_document_t_foreach_7 = range(template_account_report_payment_receipt_document_size_8)
        else:
            template_account_report_payment_receipt_document_size_8 = None
        template_account_report_payment_receipt_document_has_value_9 = False
        if isinstance(template_account_report_payment_receipt_document_t_foreach_7, Mapping):
            template_account_report_payment_receipt_document_t_foreach_7 = template_account_report_payment_receipt_document_t_foreach_7.items()
            template_account_report_payment_receipt_document_has_value_9 = True
        for index, item in enumerate(template_account_report_payment_receipt_document_t_foreach_7):
            values['inv_index'] = index
            if template_account_report_payment_receipt_document_has_value_9:
                values['inv'], values['inv_value'] = item
            else:
                values['inv'] = values['inv_value'] = item
            values['inv_first'] = values['inv_index'] == 0
            if template_account_report_payment_receipt_document_size_8 is not None:
                values['inv_last'] = index + 1 == template_account_report_payment_receipt_document_size_8
            values['inv_odd'] = index % 2
            values['inv_even'] = not values['inv_odd']
            values['inv_parity'] = 'odd' if values['inv_odd'] else 'even'
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/t/div[1]/table/tbody/t/t' , '<t t-if="inv.move_type != \'entry\'"/>'
            yield '\n                            '
            if ((values['inv'].move_type != 'entry')):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/t/div[1]/table/tbody/t/t/tr[1]/td[1]/span' , '<span t-field="inv.invoice_date"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                <tr>\n                                    <td>'
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'invoice_date', 'inv.invoice_date', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[1]/td[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.invoice_date"/>'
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
                    yield '2023-01-01'
                    yield '</span>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[1]/td[2]/span' , '<span t-field="inv.name"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '</td>\n                                    <td>'
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'name', 'inv.name', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[1]/td[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.name"/>'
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
                    yield template_text('account.report_payment_receipt_document', lang, 'INV001')
                    yield '</span>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[1]/td[3]/span' , '<span t-field="inv.ref" data-oe-demo="Sample Ref"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['data-oe-demo'] = 'Sample Ref'
                yield '</td>\n                                    <td>'
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'ref', 'inv.ref', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[1]/td[3]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.ref" data-oe-demo="Sample Ref"/>'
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
                # element: '/t/t/div[1]/table/tbody/t/t/tr[1]/td[4]' , '<td t-if="otherCurrency"/>'
                yield '</td>'
                if ((values.get('otherCurrency'))):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                    <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '></td>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[1]/td[5]/span' , '<span t-field="inv.amount_total"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                    <td class="text-end">'
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'amount_total', 'inv.amount_total', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[1]/td[5]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.amount_total"/>'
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
                    yield template_text('account.report_payment_receipt_document', lang, '100.00 USD')
                    yield '</span>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[2]' , '<tr t-foreach="inv._get_reconciled_invoices_partials()[0]" t-as="par"/>'
                yield '</td>\n                                </tr>\n                                \n                                '
                template_account_report_payment_receipt_document_t_foreach_4 = ((values['inv']._get_reconciled_invoices_partials()[0])) or []
                if isinstance(template_account_report_payment_receipt_document_t_foreach_4, Sized):
                    values['par_size'] = template_account_report_payment_receipt_document_size_5 = len(template_account_report_payment_receipt_document_t_foreach_4)
                elif (template_account_report_payment_receipt_document_t_foreach_4).__class__ == int:
                    values['par_size'] = template_account_report_payment_receipt_document_size_5 = template_account_report_payment_receipt_document_t_foreach_4
                    template_account_report_payment_receipt_document_t_foreach_4 = range(template_account_report_payment_receipt_document_size_5)
                else:
                    template_account_report_payment_receipt_document_size_5 = None
                template_account_report_payment_receipt_document_has_value_6 = False
                if isinstance(template_account_report_payment_receipt_document_t_foreach_4, Mapping):
                    template_account_report_payment_receipt_document_t_foreach_4 = template_account_report_payment_receipt_document_t_foreach_4.items()
                    template_account_report_payment_receipt_document_has_value_6 = True
                for index, item in enumerate(template_account_report_payment_receipt_document_t_foreach_4):
                    values['par_index'] = index
                    if template_account_report_payment_receipt_document_has_value_6:
                        values['par'], values['par_value'] = item
                    else:
                        values['par'] = values['par_value'] = item
                    values['par_first'] = values['par_index'] == 0
                    if template_account_report_payment_receipt_document_size_5 is not None:
                        values['par_last'] = index + 1 == template_account_report_payment_receipt_document_size_5
                    values['par_odd'] = index % 2
                    values['par_even'] = not values['par_odd']
                    values['par_parity'] = 'odd' if values['par_odd'] else 'even'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '<tr'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'tr'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/t[1]' , '<t t-set="payment" t-value="par[2]"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '>'
                    values['payment'] = ((values['par'][2]))
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[1]/span' , '<span t-field="payment.move_id.date"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                    <td>'
                    field_attrs, content, force_display = self._get_field(((values['payment'].move_id)), 'date', 'payment.move_id.date', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[2]/td[1]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="payment.move_id.date"/>'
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
                        yield '2023-01-05'
                        yield '</span>'
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[2]/span' , '<span t-field="payment.move_id.name"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '</td>\n                                    <td>'
                    field_attrs, content, force_display = self._get_field(((values['payment'].move_id)), 'name', 'payment.move_id.name', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[2]/td[2]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="payment.move_id.name"/>'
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
                        yield template_text('account.report_payment_receipt_document', lang, 'PAY001')
                        yield '</span>'
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[3]/span' , '<span t-field="payment.payment_id.memo" data-oe-demo="Payment Ref"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    attrs['data-oe-demo'] = 'Payment Ref'
                    yield '</td>\n                                    <td>'
                    field_attrs, content, force_display = self._get_field(((values['payment'].payment_id)), 'memo', 'payment.payment_id.memo', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[2]/td[3]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-field="payment.payment_id.memo" data-oe-demo="Payment Ref"/>'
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
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/t[2]' , '<t t-set="amountPayment" t-value="-(par[0].debit_amount_currency if par[2].debit &gt; 0 else par[0].credit_amount_currency)"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield '</td>'
                    values['amountPayment'] = ((-(values['par'][0].debit_amount_currency if values['par'][2].debit > 0 else values['par'][0].credit_amount_currency)))
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/t[3]' , '<t t-set="amountInvoice" t-value="-par[1]"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['amountInvoice'] = ((-values['par'][1]))
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/t[4]' , '<t t-set="currencyPayment" t-value="payment.currency_id"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['currencyPayment'] = ((values['payment'].currency_id))
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/t[5]' , '<t t-set="currencyInvoice" t-value="inv.currency_id"/>'
                    attrs = values['__qweb_attrs__'] = {}
                    yield ''
                    values['currencyInvoice'] = ((values['inv'].currency_id))
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[4]' , '<td t-if="otherCurrency" class="text-end"/>'
                    yield '\n                                    '
                    if ((values.get('otherCurrency'))):
                        attrs = values['__qweb_attrs__'] = {}
                        attrs['class'] = 'text-end'
                        yield '\n                                    <td'
                        attrs = values.pop('__qweb_attrs__', None)
                        if attrs:
                            tagName = 'td'
                            attrs = self._post_processing_att(tagName, attrs)
                            for name, value in attrs.items():
                                if value or isinstance(value, str):
                                    yield f' {escape(str(name))}="{escape(str(value))}"'
                        # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[4]/span' , '<span t-if="currencyPayment != currencyInvoice" t-out="amountPayment" t-options="{\'widget\': \'monetary\', \'display_currency\': currencyPayment}"/>'
                        yield '>'
                        if ((values.get('currencyPayment') != values.get('currencyInvoice'))):
                            values['__qweb_options__'] = (({'widget': 'monetary', 'display_currency': values.get('currencyPayment')}))
                            attrs = values['__qweb_attrs__'] = {}
                            content = ((values.get('amountPayment')))
                            widget_attrs, content, force_display = self._get_widget(content, 'amountPayment', 'span', values.pop('__qweb_options__', {}), values)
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
                                    self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[2]/td[4]/span'
                                    self.env.context['_qweb_error_path_xml'][2] = '<span t-if="currencyPayment != currencyInvoice" t-out="amountPayment" t-options="{\'widget\': \'monetary\', \'display_currency\': currencyPayment}"/>'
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
                                yield template_text('account.report_payment_receipt_document', lang, '50.00 EUR')
                                yield '</span>'
                        yield '</td>'
                    # element: '/t/t/div[1]/table/tbody/t/t/tr[2]/td[5]/span' , '<span t-out="amountInvoice" t-options="{\'widget\': \'monetary\', \'display_currency\': currencyInvoice}"/>'
                    values['__qweb_options__'] = (({'widget': 'monetary', 'display_currency': values.get('currencyInvoice')}))
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                    <td class="text-end">'
                    content = ((values.get('amountInvoice')))
                    widget_attrs, content, force_display = self._get_widget(content, 'amountInvoice', 'span', values.pop('__qweb_options__', {}), values)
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
                            self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[2]/td[5]/span'
                            self.env.context['_qweb_error_path_xml'][2] = '<span t-out="amountInvoice" t-options="{\'widget\': \'monetary\', \'display_currency\': currencyInvoice}"/>'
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
                        yield template_text('account.report_payment_receipt_document', lang, '25.00 USD')
                        yield '</span>'
                    yield '</td>\n                                </tr>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[3]/td[2]/strong/span' , '<span t-field="inv.name"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield template_text('account.report_payment_receipt_document', lang, '\n                                \n                                <tr>\n                                    <td></td>\n                                    <td><strong>Due Amount for ')
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'name', 'inv.name', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[3]/td[2]/strong/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.name"/>'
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
                    yield template_text('account.report_payment_receipt_document', lang, 'INV001')
                    yield '</span>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[3]/td[4]' , '<td t-if="otherCurrency"/>'
                yield '</strong></td>\n                                    <td></td>'
                if ((values.get('otherCurrency'))):
                    attrs = values['__qweb_attrs__'] = {}
                    yield '\n                                    <td'
                    attrs = values.pop('__qweb_attrs__', None)
                    if attrs:
                        tagName = 'td'
                        attrs = self._post_processing_att(tagName, attrs)
                        for name, value in attrs.items():
                            if value or isinstance(value, str):
                                yield f' {escape(str(name))}="{escape(str(value))}"'
                    yield '></td>'
                # element: '/t/t/div[1]/table/tbody/t/t/tr[3]/td[5]/strong/span' , '<span t-field="inv.amount_residual"/>'
                attrs = values['__qweb_attrs__'] = {}
                yield '\n                                    <td class="text-end"><strong>'
                field_attrs, content, force_display = self._get_field(((values['inv'])), 'amount_residual', 'inv.amount_residual', 'span', values.pop('__qweb_options__', {}), values)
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/t/div[1]/table/tbody/t/t/tr[3]/td[5]/strong/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span t-field="inv.amount_residual"/>'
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
                    yield template_text('account.report_payment_receipt_document', lang, '25.0 USD')
                    yield '</span>'
                yield '</strong></td>\n                                </tr>'
            yield ''
        yield '\n                    </tbody>\n                </table>'
    yield '\n            </div>\n            <div class="oe_structure"></div>\n        '
def template_account_report_payment_receipt_document_content(self, values):
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/t' , '<t t-call="web.external_layout"/>'
        yield ''
        t_call_options = values.pop('__qweb_options__', {})
        t_call_content_values = values.copy()
        qwebContent = QwebContent(self, QwebCallParameters(self.env.context, 'account.report_payment_receipt_document', 'template_account_report_payment_receipt_document_t_call_0', t_call_content_values, 'root', 'inner-content', (template_options['ref'], '/t/t', '<t t-call="web.external_layout"/>')))
        t_call_values = { 0: qwebContent}
        str(qwebContent)
        new_values = {k: v for k, v in t_call_content_values.items() if k != 0 and k != '__qweb_attrs__' and values.get(k) is not v}
        t_call_values.update(new_values)
        template = 'web.external_layout'
        yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/t', '<t t-call="web.external_layout"/>'))
        attrs = values['__qweb_attrs__'] = {}
        yield ''
def template_account_report_payment_receipt_document(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account.report_payment_receipt_document'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account.report_payment_receipt_document'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account.report_payment_receipt_document'] = code
    yield from template_account_report_payment_receipt_document_content(self, values)
template_functions = {
    'template_account_report_payment_receipt_document_t_call_0': template_account_report_payment_receipt_document_t_call_0,
    'template_account_report_payment_receipt_document_content': template_account_report_payment_receipt_document_content,
    'template_account_report_payment_receipt_document': template_account_report_payment_receipt_document,
}
