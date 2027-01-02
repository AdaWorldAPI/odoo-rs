# What is a `lambda` in the fields of Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168, as methods. By scripts/oracle/export_defaults.py.
from odoo import models


class AccountAccount(models.Model):
    _inherit = 'account.account'

    # addons/account/models/account_account.py:99
    def _default_of_company_ids(self):
        return self.env.company

    # addons/account/models/account_account.py:128
    def _default_of_display_mapping_tab(self):
        return len(self.env.user.company_ids) > 1


class AccountAnalyticAccount(models.Model):
    _inherit = 'account.analytic.account'

    # addons/analytic/models/analytic_account.py:64
    def _default_of_company_id(self):
        return self.env.company


class AccountAnalyticApplicability(models.Model):
    _inherit = 'account.analytic.applicability'

    # addons/analytic/models/analytic_plan.py:472
    def _default_of_company_id(self):
        return self.env.company


class AccountAnalyticDistributionModel(models.Model):
    _inherit = 'account.analytic.distribution.model'

    # addons/analytic/models/analytic_mixin.py:24
    def _default_of_analytic_precision(self):
        return self.env['decimal.precision'].precision_get('Percentage Analytic')

    # addons/analytic/models/analytic_distribution_model.py:34
    def _default_of_company_id(self):
        return self.env.company


class AccountAnalyticLine(models.Model):
    _inherit = 'account.analytic.line'

    # addons/analytic/models/analytic_line.py:234
    def _default_of_analytic_precision(self):
        return self.env['decimal.precision'].precision_get('Percentage Analytic')

    # addons/analytic/models/analytic_line.py:209
    def _default_of_company_id(self):
        return self.env.company

    # addons/analytic/models/analytic_line.py:201
    def _default_of_user_id(self):
        return self.env.context.get('user_id', self.env.user.id)


class AccountFiscalPosition(models.Model):
    _inherit = 'account.fiscal.position'

    # addons/account/models/partner.py:40
    def _default_of_company_id(self):
        return self.env.company


class AccountGroup(models.Model):
    _inherit = 'account.group'

    # addons/account/models/account_account.py:1536
    def _default_of_company_id(self):
        return self.env.company.root_id


class AccountJournal(models.Model):
    _inherit = 'account.journal'

    # addons/account/models/account_journal.py:172
    def _default_of_company_id(self):
        return self.env.company


class AccountLockException(models.Model):
    _inherit = 'account.lock_exception'

    # addons/account/models/account_lock_exception.py:34
    def _default_of_company_id(self):
        return self.env.company

    # addons/account/models/account_lock_exception.py:40
    def _default_of_user_id(self):
        return self.env.user


class AccountMoveLine(models.Model):
    _inherit = 'account.move.line'

    # addons/analytic/models/analytic_mixin.py:24
    def _default_of_analytic_precision(self):
        return self.env['decimal.precision'].precision_get('Percentage Analytic')


class AccountTax(models.Model):
    _inherit = 'account.tax'

    # addons/account/models/account_tax.py:126
    def _default_of_company_id(self):
        return self.env.company


class AccountTaxGroup(models.Model):
    _inherit = 'account.tax.group'

    # addons/account/models/account_tax.py:33
    def _default_of_company_id(self):
        return self.env.company


class IrAttachment(models.Model):
    _inherit = 'ir.attachment'

    # odoo/addons/base/models/ir_attachment.py:461
    def _default_of_company_id(self):
        return self.env.company


class IrCron(models.Model):
    _inherit = 'ir.cron'

    # odoo/addons/base/models/ir_cron.py:110
    def _default_of_user_id(self):
        return self.env.user


class IrSequence(models.Model):
    _inherit = 'ir.sequence'

    # odoo/addons/base/models/ir_sequence.py:151
    def _default_of_company_id(s):
        return s.env.company


class MailAlias(models.Model):
    _inherit = 'mail.alias'

    # addons/mail/models/mail_alias.py:45
    def _default_of_alias_domain_id(self):
        return self.env.company.alias_domain_id


class PaymentProvider(models.Model):
    _inherit = 'payment.provider'

    # addons/payment/models/payment_provider.py:54
    def _default_of_company_id(self):
        return self.env.company.id


class ProductPricelist(models.Model):
    _inherit = 'product.pricelist'

    # addons/product/models/product_pricelist.py:46
    def _default_of_company_id(self):
        return self.env.company


class ProductSupplierinfo(models.Model):
    _inherit = 'product.supplierinfo'

    # addons/product/models/product_supplierinfo.py:35
    def _default_of_company_id(self):
        return self.env.company.id

    # addons/product/models/product_supplierinfo.py:38
    def _default_of_currency_id(self):
        return self.env.company.currency_id.id


class ProductTemplate(models.Model):
    _inherit = 'product.template'

    # addons/account/models/product.py:51
    def _default_of_supplier_taxes_id(self):
        return self.env.companies.account_purchase_tax_id or self.env.companies.root_id.sudo().account_purchase_tax_id

    # addons/account/models/product.py:44
    def _default_of_taxes_id(self):
        return self.env.companies.account_sale_tax_id or self.env.companies.root_id.sudo().account_sale_tax_id


class ProductUom(models.Model):
    _inherit = 'product.uom'

    # addons/product/models/product_uom.py:16
    def _default_of_company_id(self):
        return self.env.company


class ResCompany(models.Model):
    _inherit = 'res.company'

    # addons/mail/models/res_company.py:15
    def _default_of_alias_domain_id(self):
        return self._default_alias_domain_id()

    # odoo/addons/base/models/res_company.py:67
    def _default_of_currency_id(self):
        return self._default_currency_id()

    # odoo/addons/base/models/res_company.py:87
    def _default_of_paperformat_id(self):
        return self.env.ref('base.paperformat_euro', raise_if_not_found=False)


class ResCurrencyRate(models.Model):
    _inherit = 'res.currency.rate'

    # odoo/addons/base/models/res_currency.py:377
    def _default_of_company_id(self):
        return self.env.company.root_id


class ResPartner(models.Model):
    _inherit = 'res.partner'

    # addons/account/models/partner.py:593
    def _default_of_display_invoice_edi_format(self):
        return len(self._fields['invoice_edi_format']._description_selection(self.env))

    # odoo/addons/base/models/res_partner.py:223
    def _default_of_tz(self):
        return self.env.context.get('tz')


class ResUsers(models.Model):
    _inherit = 'res.users'

    # odoo/addons/base/models/res_users.py:245
    def _default_of_company_id(self):
        return self.env.company.id

    # odoo/addons/base/models/res_users.py:248
    def _default_of_company_ids(self):
        return self.env.company.ids

    # odoo/addons/base/models/res_users.py:257
    def _default_of_group_ids(s):
        return s._default_groups()


class SnailmailLetter(models.Model):
    _inherit = 'snailmail.letter'

    # addons/snailmail/models/snailmail_letter.py:49
    def _default_of_color(self):
        return self.env.company.snailmail_color

    # addons/snailmail/models/snailmail_letter.py:43
    def _default_of_company_id(self):
        return self.env.company.id

    # addons/snailmail/models/snailmail_letter.py:50
    def _default_of_cover(self):
        return self.env.company.snailmail_cover

    # addons/snailmail/models/snailmail_letter.py:51
    def _default_of_duplex(self):
        return self.env.company.snailmail_duplex
