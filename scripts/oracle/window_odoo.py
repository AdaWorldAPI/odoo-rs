# Fills in the windows in which Odoo asks how a move is paid, how it is reversed and how
# an invoice is sent, as its web client does: it opens each from every move that has the button, and somebody
# changes one field after the other. Prints each `onchange` with what it gave, as
# method_odoo.py does, for method_outcomes.py.
#
# Run through `odoo-bin shell`. WINDOW_SEED chooses what is changed.
import os
import random

exec(open(os.path.join(os.environ["ORACLE"], "asked.py")).read())
rng = random.Random(int(os.environ["WINDOW_SEED"]))
exec(open(os.path.join(os.environ["ORACLE"], "window_form.py")).read())
print("DEFINED " + json.dumps({f"{model}.onchange": [c.__module__ for c in type(env[model]).__mro__ if "onchange" in vars(c)] for model in WINDOWS}), flush=True)


def fill(model, company, context):
    window = WINDOWS[model]
    on = {"company": company.id, "context": context}
    form = window.model.with_context(allowed_company_ids=company.ids, **context)
    gave = asked_one(f"{model}.onchange", form, {"values": {}, "field_names": [], "fields_spec": window.spec}, on)
    if gave is None:
        return
    held = window.applied({}, gave["value"])
    for _ in range(3):
        change = rng.choice(list(window.changes(form, held)))
        held.update(change)
        gave = asked_one(f"{model}.onchange", form, {"values": window.sent(held), "field_names": list(change), "fields_spec": window.spec}, on)
        if gave is None:
            return
        held = window.applied(held, gave.get("value", {}))
    # What need not be there can be taken away.
    if held.get("partner_bank_id"):
        held["partner_bank_id"] = False
        asked_one(f"{model}.onchange", form, {"values": window.sent(held), "field_names": ["partner_bank_id"], "fields_spec": window.spec}, on)


posted = env["account.move"].search([("state", "=", "posted")], order="id")
paid = posted.filtered(lambda move: move.move_type != "entry" and move.payment_state in ("not_paid", "partial", "in_payment"))
for move in paid:
    fill(REGISTER, move.company_id, {"active_model": "account.move.line", "active_ids": move.line_ids.ids, "dont_redirect_to_payments": True, "display_account_trust": True})
# A draft is refused, and of several at once the window says less.
moves = env["account.move"].search([], order="id")
several = [rng.sample(moves.ids, 2) for _ in range(20)] if len(moves) > 1 else []
for ids in [*([id] for id in moves.ids), *several]:
    of = env["account.move"].browse(ids)
    fill(REVERSAL, of[0].company_id, {"active_model": "account.move", "active_ids": ids} | ({"active_id": ids[0]} if len(ids) == 1 else {}))
sent = posted.filtered(lambda move: move.is_invoice(include_receipts=True))
# od-edit prints without it.
type(env["ir.actions.report"]).get_wkhtmltopdf_state = lambda self: "ok"
for move in sent:
    fill(SENDING, move.company_id, {"active_model": "account.move", "active_id": move.id, "active_ids": move.ids, "allow_partners_without_mail": True})
print("WINDOWS", len(paid), len(moves) + len(several), len(sent))
