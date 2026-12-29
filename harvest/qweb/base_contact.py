# base.contact, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 compiles it. By scripts/oracle/export_templates.py.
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
    'ref': 'base.contact',
    'ref_name': 'base.contact',
    'snippet_lang': False}
code = None
def template_base_contact_content(self, values):
        lang = self.env.context['__qweb_loaded_options']['base.contact']['lang']
        # element: '/t' , '<t/>'
        attrs = values['__qweb_attrs__'] = {}
        # element: '/t/address' , '<address t-ignore="true" class="o_portal_address mb-0"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'o_portal_address mb-0'
        yield '\n    <address'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'address'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/address/div[1]' , '<div t-if="not ((\'name\' in fields) or (address and \'address\' in fields) or (city and \'city\' in fields) or (mobile and \'mobile\' in fields) or (website and \'website\' in fields) or (email and \'email\' in fields))" class="css_non_editable_mode_hidden"/>'
        yield '>'
        if ((not (('name' in values.get('fields')) or (values.get('address') and 'address' in values.get('fields')) or (values.get('city') and 'city' in values.get('fields')) or (values.get('mobile') and 'mobile' in values.get('fields')) or (values.get('website') and 'website' in values.get('fields')) or (values.get('email') and 'email' in values.get('fields'))))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'css_non_editable_mode_hidden'
            yield '\n        <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[1]/span' , '<span class="text-muted" t-esc="name"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'text-muted'
            yield '>\n            --'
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[1]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span class="text-muted" t-esc="name"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '--\n        </div>'
        # element: '/t/address/t[1]' , '<t t-if="object.country_id.name_position != \'after\'"/>'
        yield ''
        if ((values['object'].country_id.name_position != 'after')):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/address/t[1]/t' , '<t t-call="base.contact_name"/>'
            yield ''
            t_call_options = values.pop('__qweb_options__', {})
            t_call_values = { 0: '' }
            template = 'base.contact_name'
            yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/address/t[1]/t', '<t t-call="base.contact_name"/>'))
            attrs = values['__qweb_attrs__'] = {}
            yield ''
        # element: '/t/address/div[2]' , '<div class="gap-2" t-att-itemprop="options.get(\'with_microdata\') and \'address\'" itemscope="itemscope" itemtype="http://schema.org/PostalAddress"/>'
        attrs = values['__qweb_attrs__'] = {}
        attrs['class'] = 'gap-2'
        attrs['itemscope'] = 'itemscope'
        attrs['itemtype'] = 'http://schema.org/PostalAddress'
        attrs['itemprop'] = ((values['options'].get('with_microdata') and 'address'))
        yield '\n        <div'
        attrs = values.pop('__qweb_attrs__', None)
        if attrs:
            tagName = 'div'
            attrs = self._post_processing_att(tagName, attrs)
            for name, value in attrs.items():
                if value or isinstance(value, str):
                    yield f' {escape(str(name))}="{escape(str(value))}"'
        # element: '/t/address/div[2]/div[1]' , '<div t-if="address and \'address\' in fields" t-attf-class="d-flex align-items-baseline gap-1"/>'
        yield '>\n'
        if ((values.get('address') and 'address' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-baseline gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[1]/i' , '<i t-if="not options.get(\'no_marker\')" class="fa fa-map-marker fa-fw" role="img" aria-label="Address" title="Address"/>'
            yield '>'
            if ((not values['options'].get('no_marker'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-map-marker fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Address')
                attrs['title'] = template_text('base.contact', lang, 'Address')
                yield '\n                <i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[1]/span' , '<span class="w-100 lh-sm text-break d-block" itemprop="streetAddress" t-esc="address"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'w-100 lh-sm text-break d-block'
            attrs['itemprop'] = 'streetAddress'
            yield '\n                '
            content = ((values.get('address')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[1]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span class="w-100 lh-sm text-break d-block" itemprop="streetAddress" t-esc="address"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '\n            </div>'
        # element: '/t/address/div[2]/t[1]' , '<t t-set="has_city" t-value="city and \'city\' in fields"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['has_city'] = ((values.get('city') and 'city' in values.get('fields')))
        # element: '/t/address/div[2]/t[2]' , '<t t-set="has_state" t-value="object.state_id and object.country_id.state_required"/>'
        attrs = values['__qweb_attrs__'] = {}
        yield ''
        values['has_state'] = ((values['object'].state_id and values['object'].country_id.state_required))
        # element: '/t/address/div[2]/div[2]' , '<div t-if="has_city or (country_id and \'country_id\' in fields)" t-attf-class="d-flex align-items-baseline gap-1"/>'
        yield ''
        if ((values.get('has_city') or (values.get('country_id') and 'country_id' in values.get('fields')))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-baseline gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[2]/i' , '<i t-if="not options.get(\'no_marker\')" class="fa fa-map-marker fa-fw" role="img" aria-label="Address" title="Address"/>'
            yield '>'
            if ((not values['options'].get('no_marker'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-map-marker fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Address')
                attrs['title'] = template_text('base.contact', lang, 'Address')
                yield '\n                <i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[2]/span/div/t[1]' , '<t t-if="has_city"/>'
            yield '\n                <span>\n                    <div>'
            if ((values.get('has_city'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/address/div[2]/div[2]/span/div/t[1]/span' , '<span itemprop="addressLocality" t-out="city"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['itemprop'] = 'addressLocality'
                yield '\n                            '
                content = ((values.get('city')))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[2]/span/div/t[1]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="addressLocality" t-out="city"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                # element: '/t/address/div[2]/div[2]/span/div/t[1]/t' , '<t t-if="country_id"/>'
                if ((values.get('country_id'))):
                    attrs = values['__qweb_attrs__'] = {}
                    yield ','
                yield ''
            # element: '/t/address/div[2]/div[2]/span/div/t[2]' , '<t t-if="has_state"/>'
            yield ''
            if ((values.get('has_state'))):
                attrs = values['__qweb_attrs__'] = {}
                # element: '/t/address/div[2]/div[2]/span/div/t[2]/span' , '<span itemprop="addressRegion" t-out="object.state_id.code"/>'
                attrs = values['__qweb_attrs__'] = {}
                attrs['itemprop'] = 'addressRegion'
                yield '\n                            '
                content = ((values['object'].state_id.code))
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
                        self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[2]/span/div/t[2]/span'
                        self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="addressRegion" t-out="object.state_id.code"/>'
                        yield content
                    else:
                        yield str(escape(content))
                    yield '</span>'
                yield ','
            # element: '/t/address/div[2]/div[2]/span/div/span' , '<span itemprop="addressCountry" t-out="country_id"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'addressCountry'
            yield '\n                        '
            content = ((values.get('country_id')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[2]/span/div/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="addressCountry" t-out="country_id"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '\n                    </div>\n                </span>\n            </div>'
        # element: '/t/address/div[2]/div[3]' , '<div class="d-flex align-items-center gap-1" t-if="phone and \'phone\' in fields"/>'
        yield ''
        if ((values.get('phone') and 'phone' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-center gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[3]/i' , '<i t-if="not options.get(\'no_marker\') or options.get(\'phone_icons\')" class="fa fa-phone fa-fw" role="img" aria-label="Phone" title="Phone"/>'
            yield '>'
            if ((not values['options'].get('no_marker') or values['options'].get('phone_icons'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-phone fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Phone')
                attrs['title'] = template_text('base.contact', lang, 'Phone')
                yield '\n                <i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[3]/span' , '<span class="o_force_ltr" itemprop="telephone" t-esc="phone"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'o_force_ltr'
            attrs['itemprop'] = 'telephone'
            yield ' '
            content = ((values.get('phone')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[3]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span class="o_force_ltr" itemprop="telephone" t-esc="phone"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '\n            </div>'
        # element: '/t/address/div[2]/div[4]' , '<div class="d-flex align-items-center gap-1" t-if="mobile and \'mobile\' in fields"/>'
        yield ''
        if ((values.get('mobile') and 'mobile' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-center gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[4]/i' , '<i t-if="not options.get(\'no_marker\') or options.get(\'phone_icons\')" class="fa fa-mobile fa-fw" role="img" aria-label="Mobile" title="Mobile"/>'
            yield '>'
            if ((not values['options'].get('no_marker') or values['options'].get('phone_icons'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-mobile fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Mobile')
                attrs['title'] = template_text('base.contact', lang, 'Mobile')
                yield '\n                <i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[4]/span' , '<span class="o_force_ltr" itemprop="telephone" t-esc="mobile"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'o_force_ltr'
            attrs['itemprop'] = 'telephone'
            yield ' '
            content = ((values.get('mobile')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[4]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span class="o_force_ltr" itemprop="telephone" t-esc="mobile"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '\n            </div>'
        # element: '/t/address/div[2]/div[5]' , '<div t-if="not (phone and \'phone\' in fields) and not (mobile and \'mobile\' in fields)" itemprop="telephone"/>'
        yield '\n            '
        if ((not (values.get('phone') and 'phone' in values.get('fields')) and not (values.get('mobile') and 'mobile' in values.get('fields')))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'telephone'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            yield '></div>'
        # element: '/t/address/div[2]/div[6]' , '<div class="d-flex align-items-baseline gap-1" t-if="website and \'website\' in fields"/>'
        yield ''
        if ((values.get('website') and 'website' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-baseline gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[6]/i' , '<i t-if="not options.get(\'no_marker\')" class="fa fa-globe fa-fw" role="img" aria-label="Website" title="Website"/>'
            yield '>'
            if ((not values['options'].get('no_marker'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-globe fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Website')
                attrs['title'] = template_text('base.contact', lang, 'Website')
                yield '\n                <i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[6]/a' , '<a class="text-break w-100" t-att-href="website and \'%s%s\' % (\'http://\' if \'://\' not in website else \'\',website)"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'text-break w-100'
            attrs['href'] = ((values.get('website') and '%s%s' % ('http://' if '://' not in values.get('website') else '',values.get('website'))))
            yield '\n                <a'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'a'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[6]/a/span' , '<span itemprop="website" t-esc="website"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'website'
            yield '>'
            content = ((values.get('website')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[6]/a/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="website" t-esc="website"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '</a>\n            </div>'
        # element: '/t/address/div[2]/div[7]' , '<div class="d-flex align-items-baseline gap-1" t-if="email and \'email\' in fields"/>'
        yield ''
        if ((values.get('email') and 'email' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'd-flex align-items-baseline gap-1'
            yield '\n            <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[2]/div[7]/i' , '<i t-if="not options.get(\'no_marker\')" class="fa fa-envelope fa-fw" role="img" aria-label="Email" title="Email"/>'
            yield '>'
            if ((not values['options'].get('no_marker'))):
                attrs = values['__qweb_attrs__'] = {}
                attrs['class'] = 'fa fa-envelope fa-fw'
                attrs['role'] = 'img'
                attrs['aria-label'] = template_text('base.contact', lang, 'Email')
                attrs['title'] = template_text('base.contact', lang, 'Email')
                yield '<i'
                attrs = values.pop('__qweb_attrs__', None)
                if attrs:
                    tagName = 'i'
                    attrs = self._post_processing_att(tagName, attrs)
                    for name, value in attrs.items():
                        if value or isinstance(value, str):
                            yield f' {escape(str(name))}="{escape(str(value))}"'
                yield '></i>'
            # element: '/t/address/div[2]/div[7]/span' , '<span class="text-break w-100" itemprop="email" t-esc="email"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['class'] = 'text-break w-100'
            attrs['itemprop'] = 'email'
            yield ' '
            content = ((values.get('email')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[2]/div[7]/span'
                    self.env.context['_qweb_error_path_xml'][2] = '<span class="text-break w-100" itemprop="email" t-esc="email"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '</div>'
        # element: '/t/address/div[3]' , '<div t-if="vat and \'vat\' in fields"/>'
        yield '\n        </div>'
        if ((values.get('vat') and 'vat' in values.get('fields'))):
            attrs = values['__qweb_attrs__'] = {}
            yield '\n        <div'
            attrs = values.pop('__qweb_attrs__', None)
            if attrs:
                tagName = 'div'
                attrs = self._post_processing_att(tagName, attrs)
                for name, value in attrs.items():
                    if value or isinstance(value, str):
                        yield f' {escape(str(name))}="{escape(str(value))}"'
            # element: '/t/address/div[3]/span[1]' , '<span t-esc="vat_label"/>'
            attrs = values['__qweb_attrs__'] = {}
            yield '>'
            content = ((values.get('vat_label')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[3]/span[1]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span t-esc="vat_label"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            # element: '/t/address/div[3]/span[2]' , '<span itemprop="vatID" t-esc="vat"/>'
            attrs = values['__qweb_attrs__'] = {}
            attrs['itemprop'] = 'vatID'
            yield ': '
            content = ((values.get('vat')))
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
                    self.env.context['_qweb_error_path_xml'][1] = '/t/address/div[3]/span[2]'
                    self.env.context['_qweb_error_path_xml'][2] = '<span itemprop="vatID" t-esc="vat"/>'
                    yield content
                else:
                    yield str(escape(content))
                yield '</span>'
            yield '</div>'
        # element: '/t/address/t[2]' , '<t t-if="object.country_id and object.country_id.name_position == \'after\'"/>'
        yield ''
        if ((values['object'].country_id and values['object'].country_id.name_position == 'after')):
            attrs = values['__qweb_attrs__'] = {}
            # element: '/t/address/t[2]/t' , '<t t-call="base.contact_name"/>'
            yield ''
            t_call_options = values.pop('__qweb_options__', {})
            t_call_values = { 0: '' }
            template = 'base.contact_name'
            yield QwebCallParameters(t_call_options, template, None, t_call_values, True, 't-call', (template_options['ref'], '/t/address/t[2]/t', '<t t-call="base.contact_name"/>'))
            attrs = values['__qweb_attrs__'] = {}
            yield ''
        yield '\n    </address>'
def template_base_contact(self, values):
    if 'xmlid' not in values:
        values['xmlid'] = 'base.contact'
        values['viewid'] = None
    self.env.context['__qweb_loaded_functions'].update(template_functions)
    self.env.context['__qweb_loaded_options']['base.contact'] = {**template_options, 'lang': self.env.context.get('lang')}
    self.env.context['__qweb_loaded_codes']['base.contact'] = code
    yield from template_base_contact_content(self, values)
template_functions = {
    'template_base_contact_content': template_base_contact_content,
    'template_base_contact': template_base_contact,
}
