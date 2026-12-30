# When the window of account.move.reversal shows what, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_windows.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _reversal_window(self, wizard):
        return [
            bool(wizard.move_type == 'entry'),
        ]
