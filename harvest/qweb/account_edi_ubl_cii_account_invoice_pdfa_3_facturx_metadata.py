# account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata',
    'ref_name': 'account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata',
    'snippet_lang': False}
code = None
def template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[2]/dc:title/rdf:Alt/rdf:li' , '<rdf:li xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" t-att="{\'xml:lang\': \'x-default\'}" t-out="title"/>'
        attrs = values['__qweb_attrs__'] = {}
        atts_value = (({'xml:lang': 'x-default'}))
        if isinstance(atts_value, dict):
            attrs.update(atts_value)
        elif isinstance(atts_value, (list, tuple)) and not isinstance(atts_value[0], (list, tuple)):
            attrs.update([atts_value])
        elif isinstance(atts_value, (list, tuple)):
            attrs.update(dict(atts_value))
        yield template_text('account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata', lang, '\n            <x:xmpmeta xmlns:x="adobe:ns:meta/">\n                <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">\n                    <rdf:Description xmlns:pdfaid="http://www.aiim.org/pdfa/ns/id/" rdf:about="">\n                        <pdfaid:part>3</pdfaid:part>\n                        <pdfaid:conformance>A</pdfaid:conformance>\n                    </rdf:Description>\n                    <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/" rdf:about="">\n                        <dc:title>\n                            <rdf:Alt>\n                                ')
        content = ((values.get('title')))
        if content is not None and content is not False:
            yield '<rdf:li'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = '{http://www.w3.org/1999/02/22-rdf-syntax-ns#}li'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/x:xmpmeta/rdf:RDF/rdf:Description[2]/dc:title/rdf:Alt/rdf:li'
                self.env.context['_qweb_error_path_xml'][2] = '<rdf:li xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" t-att="{\'xml:lang\': \'x-default\'}" t-out="title"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</rdf:li>'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[2]/dc:description/rdf:Alt/rdf:li' , '<rdf:li xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" t-att="{\'xml:lang\': \'x-default\'}"/>'
        attrs = values['__qweb_attrs__'] = {}
        atts_value = (({'xml:lang': 'x-default'}))
        if isinstance(atts_value, dict):
            attrs.update(atts_value)
        elif isinstance(atts_value, (list, tuple)) and not isinstance(atts_value[0], (list, tuple)):
            attrs.update([atts_value])
        elif isinstance(atts_value, (list, tuple)):
            attrs.update(dict(atts_value))
        yield template_text('account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata', lang, '\n                            </rdf:Alt>\n                        </dc:title>\n                        <dc:creator>\n                            <rdf:Seq>\n                                <rdf:li>Odoo</rdf:li>\n                            </rdf:Seq>\n                        </dc:creator>\n                        <dc:description>\n                            <rdf:Alt>\n                                <rdf:li')
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.w3.org/1999/02/22-rdf-syntax-ns#}li'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[4]/xmp:CreateDate' , '<ns0:CreateDate xmlns:ns0="http://ns.adobe.com/xap/1.0/" t-out="date"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata', lang, '>Invoice generated by Odoo</rdf:li>\n                            </rdf:Alt>\n                        </dc:description>\n                    </rdf:Description>\n                    <rdf:Description xmlns:pdf="http://ns.adobe.com/pdf/1.3/" rdf:about="">\n                        <pdf:Producer>Odoo</pdf:Producer>\n                    </rdf:Description>\n                    <rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" rdf:about="">\n                        <xmp:CreatorTool>Odoo</xmp:CreatorTool>\n                        ')
        content = ((values.get('date')))
        if content is not None and content is not False:
            yield '<xmp:CreateDate'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = '{http://ns.adobe.com/xap/1.0/}CreateDate'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/x:xmpmeta/rdf:RDF/rdf:Description[4]/xmp:CreateDate'
                self.env.context['_qweb_error_path_xml'][2] = '<ns0:CreateDate xmlns:ns0="http://ns.adobe.com/xap/1.0/" t-out="date"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</xmp:CreateDate>'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[4]/xmp:ModifyDate' , '<ns0:ModifyDate xmlns:ns0="http://ns.adobe.com/xap/1.0/" t-out="date"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                        '
        content = ((values.get('date')))
        if content is not None and content is not False:
            yield '<xmp:ModifyDate'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = '{http://ns.adobe.com/xap/1.0/}ModifyDate'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '>'
            if isinstance(content, QwebContent):
                self.env.context['_qweb_error_path_xml'][0] = template_options['ref']
                self.env.context['_qweb_error_path_xml'][1] = '/t/x:xmpmeta/rdf:RDF/rdf:Description[4]/xmp:ModifyDate'
                self.env.context['_qweb_error_path_xml'][2] = '<ns0:ModifyDate xmlns:ns0="http://ns.adobe.com/xap/1.0/" t-out="date"/>'
                yield content
            else:
                yield str(escape(content))
            yield '</xmp:ModifyDate>'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:schema' , '<ns0:schema xmlns:ns0="http://www.aiim.org/pdfa/ns/schema#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '\n                    </rdf:Description>\n                    <rdf:Description xmlns:pdfaExtension="http://www.aiim.org/pdfa/ns/extension/" xmlns:pdfaProperty="http://www.aiim.org/pdfa/ns/property#" xmlns:pdfaSchema="http://www.aiim.org/pdfa/ns/schema#" rdf:about="">\n                        <pdfaExtension:schemas>\n                            <rdf:Bag>\n                                <rdf:li rdf:parseType="Resource">\n                                    <pdfaSchema:schema'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/schema#}schema'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[1]/pdfaProperty:name' , '<ns0:name xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield template_text('account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata', lang, '>Factur-X PDFA Extension Schema</pdfaSchema:schema>\n                                    <pdfaSchema:namespaceURI>urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#</pdfaSchema:namespaceURI>\n                                    <pdfaSchema:prefix>fx</pdfaSchema:prefix>\n                                    <pdfaSchema:property>\n                                        <rdf:Seq>\n                                            <rdf:li rdf:parseType="Resource">\n                                                <pdfaProperty:name')
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}name'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[1]/pdfaProperty:valueType' , '<ns0:valueType xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>DocumentFileName</pdfaProperty:name>\n                                                <pdfaProperty:valueType'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}valueType'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[1]/pdfaProperty:category' , '<ns0:category xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>Text</pdfaProperty:valueType>\n                                                <pdfaProperty:category'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}category'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[1]/pdfaProperty:description' , '<ns0:description xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>external</pdfaProperty:category>\n                                                <pdfaProperty:description'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}description'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[2]/pdfaProperty:name' , '<ns0:name xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>name of the embedded XML invoice file</pdfaProperty:description>\n                                            </rdf:li>\n                                            <rdf:li rdf:parseType="Resource">\n                                                <pdfaProperty:name'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}name'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[2]/pdfaProperty:valueType' , '<ns0:valueType xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>DocumentType</pdfaProperty:name>\n                                                <pdfaProperty:valueType'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}valueType'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[2]/pdfaProperty:category' , '<ns0:category xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>Text</pdfaProperty:valueType>\n                                                <pdfaProperty:category'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}category'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[2]/pdfaProperty:description' , '<ns0:description xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>external</pdfaProperty:category>\n                                                <pdfaProperty:description'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}description'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[3]/pdfaProperty:name' , '<ns0:name xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>INVOICE</pdfaProperty:description>\n                                            </rdf:li>\n                                            <rdf:li rdf:parseType="Resource">\n                                                <pdfaProperty:name'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}name'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[3]/pdfaProperty:valueType' , '<ns0:valueType xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>Version</pdfaProperty:name>\n                                                <pdfaProperty:valueType'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}valueType'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[3]/pdfaProperty:category' , '<ns0:category xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>Text</pdfaProperty:valueType>\n                                                <pdfaProperty:category'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}category'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[3]/pdfaProperty:description' , '<ns0:description xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>external</pdfaProperty:category>\n                                                <pdfaProperty:description'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}description'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[4]/pdfaProperty:name' , '<ns0:name xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>The actual version of the Factur-X XML schema</pdfaProperty:description>\n                                            </rdf:li>\n                                            <rdf:li rdf:parseType="Resource">\n                                                <pdfaProperty:name'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}name'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[4]/pdfaProperty:valueType' , '<ns0:valueType xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>ConformanceLevel</pdfaProperty:name>\n                                                <pdfaProperty:valueType'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}valueType'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[4]/pdfaProperty:category' , '<ns0:category xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>Text</pdfaProperty:valueType>\n                                                <pdfaProperty:category'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}category'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[5]/pdfaExtension:schemas/rdf:Bag/rdf:li/pdfaSchema:property/rdf:Seq/rdf:li[4]/pdfaProperty:description' , '<ns0:description xmlns:ns0="http://www.aiim.org/pdfa/ns/property#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>external</pdfaProperty:category>\n                                                <pdfaProperty:description'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{http://www.aiim.org/pdfa/ns/property#}description'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[6]/fx:ConformanceLevel' , '<ns0:ConformanceLevel xmlns:ns0="urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>The conformance level of the embedded Factur-X data</pdfaProperty:description>\n                                            </rdf:li>\n                                        </rdf:Seq>\n                                    </pdfaSchema:property>\n                                </rdf:li>\n                            </rdf:Bag>\n                        </pdfaExtension:schemas>\n                    </rdf:Description>\n                    <rdf:Description xmlns:fx="urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#" rdf:about="">\n                        <fx:ConformanceLevel'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#}ConformanceLevel'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/x:xmpmeta/rdf:RDF/rdf:Description[6]/fx:DocumentType' , '<ns0:DocumentType xmlns:ns0="urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#" t-translation="off"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield '>EXTENDED</fx:ConformanceLevel>\n                        <fx:DocumentFileName>factur-x.xml</fx:DocumentFileName>\n                        <fx:DocumentType'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = '{urn:factur-x:pdfa:CrossIndustryDocument:invoice:1p0#}DocumentType'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        yield '>INVOICE</fx:DocumentType>\n                        <fx:Version>1.0</fx:Version>\n                    </rdf:Description>\n                </rdf:RDF>\n            </x:xmpmeta>'
def template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['account_edi_ubl_cii.account_invoice_pdfa_3_facturx_metadata'] = code
    yield from template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata_content(self, values)
template_functions = {
    'template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata_content': template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata_content,
    'template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata': template_account_edi_ubl_cii_account_invoice_pdfa_3_facturx_metadata,
}
