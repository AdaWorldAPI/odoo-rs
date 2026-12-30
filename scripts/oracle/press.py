# Read by edit_odoo.py with EDIT_BUTTONS: presses the buttons of the form, with the
# context that the form gives them, with which Odoo checks analytic plans too. After enough bills of a vendor, one with an
# unusual amount is not posted: Odoo asks first.
exec(open(os.path.join(os.environ["ORACLE"], "form_buttons.py")).read())
PRESSED = ("action_post", "button_draft", "button_cancel", "button_hash", "button_set_checked")
opened = collections.Counter()


def press(move, among=PRESSED):
    own = move.with_context(allowed_company_ids=company_ids)
    known = [(name, context) for name, _, context, _ in buttons_of(own) if name in among]
    if not known:
        return
    name, context = rng.choice(known)

    def pressed():
        window = getattr(own.with_context(**context), name)()
        opened[name, window["name"] if isinstance(window, dict) else None] += 1
        return True

    attempt(pressed, "pressed", ["press", move.id, name])


expense = account("expense")
for month in range(24):
    vals = {"move_type": "in_invoice", "partner_id": vendor.id, "ref": f"MONTHLY-{month}", "invoice_date": datetime.date(2023 + month // 12, month % 12 + 1, 5)}
    amount = 100.0 + month % 3 if month < 22 else 99999.0
    line = {"name": "Rent", "price_unit": amount, "quantity": 1.0, "account_id": expense.id, "tax_ids": [[6, 0, []]]}
    if month % 5:
        # Another month has not enough of it, and is refused.
        line["analytic_distribution"] = {str(analytic[0].id): 100 if month % 4 else 60}
    printed = [{"company": company_ids[0]}, {k: plain(v) for k, v in vals.items()}, [line]]
    bill = attempt(lambda: env["account.move"].create({**vals, "invoice_line_ids": [Command.create(dict(line))]}), "created", printed)
    if bill:
        press(bill, ["action_post"])
for _ in range(3):
    for move in env["account.move"].search([("company_id", "=", company_ids[0]), ("id", "not in", seeded["leave"])], order="id"):
        if rng.random() < 0.4:
            press(move)
print("PRESSED", dict(opened))
