"""Whether Odoo's server is asked about a contact is for whoever runs this to say. Where it
is not, Odoo's state for a contact that nobody has looked up yet is what it has, and not
that it is no part of the network. It is compiled like Odoo's own code, behind it.
"""
from odoo import models
from odoo_rs import may_look_up


class ResPartner(models.Model):
    _inherit = 'res.partner'

    def _get_peppol_verification_state(self, peppol_endpoint, peppol_eas, invoice_edi_format, process_type='billing'):
        if not may_look_up():
            return 'not_verified'
        return super()._get_peppol_verification_state(peppol_endpoint, peppol_eas, invoice_edi_format, process_type=process_type)
