# Fills in the window in which Odoo asks how a move is paid, as its web client
# does: it opens the window from every move that has the button, and somebody
# changes one field after the other. Prints each `onchange` with what it gave, as
# method_odoo.py does, for method_outcomes.py.
#
# Run through `odoo-bin shell`. PAY_SEED chooses what is changed.
import os
import random

exec(open(os.path.join(os.environ["ORACLE"], "asked.py")).read())
rng = random.Random(int(os.environ["PAY_SEED"]))
exec(open(os.path.join(os.environ["ORACLE"], "pay_form.py")).read())
print("DEFINED " + json.dumps({f"{REGISTER}.onchange": [c.__module__ for c in type(Register).__mro__ if "onchange" in vars(c)]}), flush=True)
moves = env["account.move"].search([("state", "=", "posted"), ("move_type", "!=", "entry"), ("payment_state", "in", ("not_paid", "partial", "in_payment"))], order="id")
print("PAID", len(moves))
for move in moves:
    context = {"active_model": "account.move.line", "active_ids": move.line_ids.ids, "dont_redirect_to_payments": True, "display_account_trust": True}
    on = {"company": move.company_id.id, "context": context}
    form = Register.with_context(allowed_company_ids=[on["company"]], **context)
    gave = asked_one(f"{REGISTER}.onchange", form, {"values": {}, "field_names": [], "fields_spec": spec}, on)
    if gave is None:
        continue
    held = applied({}, gave["value"])
    for _ in range(3):
        change = rng.choice(list(changes(form, held)))
        held.update(change)
        gave = asked_one(f"{REGISTER}.onchange", form, {"values": sent(held), "field_names": list(change), "fields_spec": spec}, on)
        if gave is None:
            break
        held = applied(held, gave.get("value", {}))
