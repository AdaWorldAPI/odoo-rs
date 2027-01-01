# When the window of account.move.send.wizard shows what, as Odoo 19.0 at 9cd6f090a8a21d9531c70ceec7f5c51271e24168 has it. By scripts/oracle/export_windows.py.
from odoo import models


class IrUiView(models.Model):
    _inherit = 'ir.ui.view'

    def _sending_window(self, wizard):
        return [
            bool(not (wizard.sending_methods or [])),
            bool(wizard.sending_methods or []),
            bool(not (wizard.alerts or [])),
            bool(not (wizard.extra_edi_checkboxes or [])),
            bool(not wizard.display_pdf_report_id or 'email' in (wizard.sending_methods or [])),
            bool('email' not in (wizard.sending_methods or [])),
            bool('email' not in (wizard.sending_methods or []) or not wizard.display_pdf_report_id),
            bool('email' in (wizard.sending_methods or [])),
            bool(not wizard.display_attachments_widget),
        ]
