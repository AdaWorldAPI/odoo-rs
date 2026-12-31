# Renders the document of every move through Odoo, as an invoice and as a
# proforma, for document_parity.sh. DOCUMENTS gets what each gave as a JSON
# string, or null where Odoo raised, ASK what `od-edit --ask` is to be asked, a
# line for each.
#
# With PRINTS the documents are those that Odoo prints, and that file gets them
# with their paper for `od-edit --print`.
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
prints = os.environ.get("PRINTS")
prints = prints and open(prints, "w")
for_print = [["report_type", "pdf"]] if prints else []
with open(os.environ["DOCUMENTS"], "w") as documents, open(os.environ["ASK"], "w") as asked:
    for move in env["account.move"].sudo().browse(every):
        company = move.company_id.id
        report = env["ir.actions.report"].with_context(allowed_company_ids=[company])
        for proforma in (False, True):
            data = [["proforma", proforma], *for_print]
            try:
                with env.cr.savepoint():
                    html = report._render_qweb_html(REPORT, move.ids, data=dict(data))[0].decode()
            except Exception as e:
                print("RAISED", move, repr(e))
                html = None
            documents.write(json.dumps(html) + "\n")
            if prints and html:
                paper = report._get_report(REPORT).get_paperformat()
                sides = [getattr(paper, f"margin_{side}") for side in ("top", "right", "bottom", "left")]
                size = [paper.print_page_width, paper.print_page_height]
                prints.write(json.dumps({"html": html, "paper": size + sides}) + "\n")
            given = {"report_ref": REPORT, "docids": move.ids, "data": {"dict": data}}
            asked.write(json.dumps([RENDER, [], given, {"company": company, "context": {}}]) + "\n")
