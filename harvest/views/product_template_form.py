# What the client evaluates in the form of product.template, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_form.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _form_of_product(self, product, context):
        return [
            bool(product.get('product_variant_count') <= 1),
            bool(product.get('type') == 'combo'),
            bool(product.get('type') != 'combo'),
            bool(not product.get('product_tooltip')),
            bool(product.get('type') == 'combo' and (product.get('type') == 'combo' or (not product.get('is_product_variant') and (product.get('product_variant_count') > 1 or (product.get('product_variant_count') == 0 and product.get('is_dynamically_created')))))),
            bool(product.get('type') == 'combo' or (not product.get('is_product_variant') and (product.get('product_variant_count') > 1 or (product.get('product_variant_count') == 0 and product.get('is_dynamically_created'))))),
            bool(not product.get('purchase_ok') or product.get('type') == 'combo'),
            bool(product.get('product_variant_count') > 1),
            bool(product.get('product_variant_count') > 1 or (product.get('product_variant_count') == 0 and product.get('valid_product_template_attribute_line_ids')) or product.get('type') in ['service', 'combo']),
            bool(not product.get('sale_ok')),
            bool(product.get('product_variant_count') > 1 and (not product.get('is_product_variant')) or (product.get('type') != 'consu' or product.get('type') in ['service', 'combo'])),
            bool(product.get('type') in ['service', 'combo']),
            bool(product.get('type') in ['service', 'combo'] or product.get('type') != 'consu'),
            bool(product.get('type') in ['service', 'combo'] or product.get('type') != 'consu' or (product.get('product_variant_count') > 1 and (not product.get('is_product_variant')))),
        ]

    def _form_of_variant(self, line, product, context):
        return [
            bool(line['id']),
        ]

    def _form_of_price(self, line, product, context):
        return [
            bool(line.get('display_applied_on') != '2_product_category'),
            bool(line.get('display_applied_on') != '1_product'),
            bool(line.get('product_variant_count') < 2),
            bool(line.get('display_applied_on') == '1_product' and line.get('compute_price') == 'fixed_price'),
            bool(line.get('compute_price') != 'fixed'),
            bool(not line.get('product_uom_name') or line.get('compute_price') != 'fixed'),
            bool(line.get('compute_price') != 'percentage'),
            bool(line.get('compute_price') != 'percentage' and (line.get('compute_price') != 'formula' or line.get('base') != 'pricelist')),
            bool(line.get('compute_price') != 'formula'),
            bool(line.get('base') == 'standard_price' or line.get('compute_price') != 'formula'),
            bool(line.get('base') != 'standard_price' or line.get('compute_price') != 'formula'),
            bool(line.get('is_pricelist_required')),
            bool(product.get('product_variant_count') < 2),
            bool(line.get('compute_price') != 'fixed' or not line.get('product_uom_name')),
            bool(line.get('compute_price') != 'formula' or line.get('base') != 'pricelist'),
            bool(line.get('base') != 'pricelist'),
            bool(line.get('compute_price') == 'formula' and line.get('base') == 'pricelist'),
            bool(line.get('compute_price') != 'formula' or line.get('base') == 'standard_price'),
            bool(line.get('compute_price') != 'formula' or line.get('base') != 'standard_price'),
        ]

    def _form_domain_of_product(self, number, line, product, context):
        if number == 0:
            return (product.get('company_id') and [('company_id', 'in', [product.get('company_id')] + [False])] or [('company_id', '=', False)]) + []
        if number == 1:
            return []
        if number == 2:
            return [('type_tax_use', '=', 'sale')]
        if number == 3:
            return [('type_tax_use', '=', 'purchase')]
        if number == 4:
            return [('account_type', 'not in', ('asset_receivable', 'liability_payable', 'asset_cash', 'liability_credit_card', 'off_balance'))]
        if number == 5:
            return []
        if number == 6:
            return [('attribute_id', '=', line.get('attribute_id'))]
        if number == 7:
            return (line.get('company_id') and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [line.get('company_id')])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + []
        if number == 8:
            return (line.get('company_id') and ['|', ('company_id', '=', False), ('company_id', 'parent_of', [line.get('company_id')])] or ['|', ('company_id', '=', False), ('company_id', 'parent_of', '')]) + [('product_tmpl_id', '=', line.get('product_tmpl_id'))]
        if number == 9:
            return [('id', '!=', line.get('pricelist_id'))]
        if number == 10:
            return (line.get('company_id') and [('company_id', 'in', [line.get('company_id')] + [False])] or [('company_id', '=', False)]) + []
        return []

    def _form_context_of_product(self, of, name, line, product, context):
        if of == 'product' and name == 'taxes_id':
            return {'default_type_tax_use': 'sale', 'search_default_sale': 1, 'search_default_domestictax': 1, 'append_fields': ['company_id']}
        if of == 'product' and name == 'supplier_taxes_id':
            return {'default_type_tax_use': 'purchase', 'search_default_purchase': 1, 'search_default_domestictax': 1, 'append_fields': ['company_id']}
        if of == 'product' and name == 'attribute_line_ids':
            return {'show_attribute': False}
        if of == 'product' and name == 'uom_ids':
            return {'product_id': product.get('product_variant_id') if product.get('product_variant_count') == 1 else False, 'product_ids': product.get('product_variant_ids'), 'show_variant_name': product.get('product_variant_count') > 1}
        if of == 'product' and name == 'product_tag_ids':
            return {'product_template_id': product['id']}
        if of == 'product' and name == 'pricelist_rule_ids':
            return {'form_view_ref': 'product.product_pricelist_item_product_template_form_view'}
        if of == 'attribute_line_ids' and name == 'value_ids':
            return {'default_attribute_id': line.get('attribute_id'), 'show_attribute': False}
        return {}
