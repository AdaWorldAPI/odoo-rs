# Renders the document of every move through Odoo, as an invoice and as a
# proforma, for document_parity.sh. DOCUMENTS gets what each gave as a JSON
# string, or null where Odoo raised, ASK what `od-edit --ask` is to be asked, a
# line for each.
#
# Run through `odoo-bin shell`.
import json
import os

# DOCUMENT_USER is the login of who asks, for whom Odoo checks what it reads.
every = env["account.move"].search([], order="id").ids
if login := os.environ.get("DOCUMENT_USER"):
    env = env(user=env["res.users"].search([("login", "=", login)]).id)
RENDER = "ir.actions.report._render_qweb_html"
REPORT = "account.account_invoices"
with open(os.environ["DOCUMENTS"], "w") as documents, open(os.environ["ASK"], "w") as asked:
    for move in env["account.move"].sudo().browse(every):
        company = move.company_id.id
        report = env["ir.actions.report"].with_context(allowed_company_ids=[company])
        for proforma in (False, True):
            try:
                with env.cr.savepoint():
                    html = report._render_qweb_html(REPORT, move.ids, data={"proforma": proforma})[0].decode()
            except Exception as e:
                print("RAISED", move, repr(e))
                html = None
            documents.write(json.dumps(html) + "\n")
            given = {"report_ref": REPORT, "docids": move.ids, "data": {"dict": [["proforma", proforma]]}}
            asked.write(json.dumps([RENDER, [], given, {"company": company, "context": {}}]) + "\n")
