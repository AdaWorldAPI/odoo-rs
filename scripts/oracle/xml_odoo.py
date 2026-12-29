# Makes the electronic invoice of every posted move through Odoo, in each format
# of account_edi_ubl_cii, for document_parity.sh. DOCUMENTS gets what each call
# gave, as Python shows it and as a JSON string, or null where Odoo raised, ASK what
# `od-edit --ask` is to be asked, a line for each. Last for each move comes the
# file that a user downloads, in the format of the customer and with its name.
#
# Run through `odoo-bin shell`.
import json
import os

# DOCUMENT_USER is the login of who asks, for whom Odoo checks what it reads.
if login := os.environ.get("DOCUMENT_USER"):
    env = env(user=env["res.users"].search([("login", "=", login)]).id)
FORMATS = ("ubl_20", "ubl_21", "ubl_bis3", "ubl_nl", "ubl_de", "ubl_a_nz", "ubl_sg", "ubl_efff", "cii")

with open(os.environ["DOCUMENTS"], "w") as gave, open(os.environ["ASK"], "w") as asked:
    moves = env["account.move"].search([("state", "=", "posted"), ("move_type", "in", ("out_invoice", "out_refund", "in_invoice", "in_refund"))], order="id")
    for move in moves:
        context = {"allowed_company_ids": move.company_id.ids}
        of_move = {"invoice": {"records": ["account.move", move.ids]}}
        asks = [(env[f"account.edi.xml.{of}"], "_export_invoice", of_move) for of in FORMATS]
        asks.append((move, "_get_invoice_legal_documents", {"filetype": "ubl", "allow_fallback": True}))
        for records, method, given in asks:
            here = {"invoice": move.with_context(**context)} if given is of_move else given
            try:
                with env.cr.savepoint():
                    said = repr(getattr(records.with_context(**context), method)(**here))
            except Exception as e:
                print("RAISED", records._name, method, repr(e)[:200])
                said = None
            gave.write(json.dumps(said) + "\n")
            on = {"company": move.company_id.id, "context": {}}
            asked.write(json.dumps([f"{records._name}.{method}", records.ids, given, on]) + "\n")
    print("ASKED", len(moves))
