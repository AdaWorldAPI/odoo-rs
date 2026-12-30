# When the window of validate.account.move shows what, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_question.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _question(self, wizard):
        return [
            not (not wizard.is_entries),
            not (wizard.is_entries),
            not (not wizard.display_force_post),
            not (not wizard.display_force_hash),
            not (not wizard.abnormal_date_partner_ids),
            not (not wizard.abnormal_amount_partner_ids),
        ], ('validate_move', {'validate_analytic': True})
