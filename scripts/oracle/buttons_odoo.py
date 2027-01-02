# Which buttons the form of every move has for a user, and which payments stand below its
# lines or are offered there, for document_parity.sh.
# DOCUMENTS gets them as Python shows them and as a JSON string, or null where Odoo
# raised, in the words of its source, ASK what `od-edit --ask` is to be asked, a line for each.
#
# Run through `odoo-bin shell`. DOCUMENT_USER is the login of who asks.
import json
import os

exec(open(os.path.join(os.environ["ORACLE"], "form_buttons.py")).read())
every = env["account.move"].search([], order="id").ids
if login := os.environ.get("DOCUMENT_USER"):
    env = env(user=env["res.users"].search([("login", "=", login)]).id)
PAYMENTS = ["invoice_has_outstanding", "invoice_outstanding_credits_debits_widget", "invoice_payments_widget"]
with open(os.environ["DOCUMENTS"], "w") as documents, open(os.environ["ASK"], "w") as asked:
    for move in env["account.move"].sudo().browse(every):
        company = move.company_id.id
        one = env["account.move"].with_context(allowed_company_ids=[company], lang=None).browse(move.id)
        buttons = ["ir.ui.view._move_buttons", [], {"move": {"records": ["account.move", move.ids]}}]
        payments = ["account.move.read", move.ids, {"fields": PAYMENTS}]
        for question, answer in ((buttons, lambda: buttons_of(one)), (payments, lambda: one.read(PAYMENTS))):
            try:
                given = repr(answer())
            except Exception as e:
                print("RAISED", move, repr(e))
                given = None
            documents.write(json.dumps(given) + "\n")
            asked.write(json.dumps([*question, {"company": company, "context": {}}]) + "\n")
print("ASKED", len(every))
