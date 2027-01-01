# Read by edit_odoo.py with EDIT_BUTTONS: presses the buttons of the form, with the
# context that the form gives them, with which Odoo checks analytic plans too. After enough bills of a vendor, one with an
# unusual amount is not posted: Odoo asks first. That window is left alone, or
# confirmed with some of the boxes that it has. The windows of a payment and of a credit
# note are filled in, and one of their buttons pressed. The buttons of payments come last.
from odoo import fields

exec(open(os.path.join(os.environ["ORACLE"], "form_buttons.py")).read())
exec(open(os.path.join(os.environ["ORACLE"], "window_form.py")).read())
FILLED = ("action_register_payment", "action_reverse")
PRESSED = (*FILLED, "action_post", "button_draft", "button_cancel", "button_hash", "button_set_checked")
OF_PAYMENT = ("action_post", "action_validate", "action_reject", "action_draft", "action_cancel", "mark_as_sent", "unmark_as_sent")
opened = collections.Counter()
QUESTION = "validate.account.move"
# The boxes of that window, each with the moves that it has it for.
BOXES = {
    "ignore_abnormal_amount": lambda move: move.abnormal_amount_warning,
    "ignore_abnormal_date": lambda move: move.abnormal_date_warning,
    "force_post": lambda move: (move.date or move.invoice_date or TODAY) > TODAY,
    "force_hash": lambda move: move.restrict_mode_hash_table,
}
TODAY = fields.Date.context_today(env["account.move"])


def press(move, among=PRESSED):
    own = move.with_context(allowed_company_ids=company_ids)
    known = [(name, context) for name, _, context, _ in buttons_of(own) if name in among]
    if not known:
        return
    name, context = rng.choice(known)

    if name in FILLED:
        filled = {"steps": [], "does": None}

        def done():
            window = getattr(own.with_context(**context), name)()
            WINDOWS[window["res_model"]].fill_in({**own.env.context, **context, **context_of(own, window)}, filled)
            opened[filled["does"], len(filled["steps"])] += 1
            return True

        attempt(done, "pressed", ["press", move.id, name, filled])
        return
    asks = name == "action_post" and (own.abnormal_amount_warning or own.abnormal_date_warning)
    boxes = [box for box, has in BOXES.items() if asks and has(own)]
    answer = {box: True for box in boxes if rng.random() < 0.3} if asks and rng.random() < 0.7 else None

    def pressed():
        window = getattr(own.with_context(**context), name)()
        if isinstance(window, dict) and window.get("res_model") == QUESTION and answer is not None:
            opened["confirmed", *answer] += 1
            wizard = env[QUESTION].with_context(own.env.context).browse(window["res_id"])
            if answer:
                wizard.write(answer)
            window = wizard.with_context(validate_analytic=True).validate_move()
        opened[name, window.get("name") if isinstance(window, dict) else None] += 1
        return True

    attempt(pressed, "pressed", ["press", move.id, name] + ([answer] if answer is not None else []))


expense = account("expense")


def rent(supplier, number, day, amount):
    """ A bill for the rent, and somebody posts it. """
    vals = {"move_type": "in_invoice", "partner_id": supplier.id, "ref": f"MONTHLY-{supplier.id}-{number}", "invoice_date": day}
    line = {"name": "Rent", "price_unit": amount, "quantity": 1.0, "account_id": expense.id, "tax_ids": [[6, 0, []]]}
    if number % 5:
        # Another month has not enough of it, and is refused.
        line["analytic_distribution"] = {str(analytic[0].id): 60 if number % 8 == 0 else 100}
    printed = [{"company": company_ids[0]}, {k: plain(v) for k, v in vals.items()}, [line]]
    bill = attempt(lambda: env["account.move"].create({**vals, "invoice_line_ids": [Command.create(dict(line))]}), "created", printed)
    if bill:
        press(bill, ["action_post"])


for supplier in (vendor, *rng.sample([partner for partner in partners if partner != vendor], 3)):
    for month in range(16):
        rent(supplier, month, datetime.date(2023 + month // 12, month % 12 + 1, 5), 100.0 + month % 3)
    # Too much, too early, both, and too much for a day to come.
    for number, (day, amount) in enumerate([(datetime.date(2024, 5, 5), 99999.0), (datetime.date(2024, 5, 8), 101.0), (datetime.date(2024, 5, 9), 555555.0), (TODAY + datetime.timedelta(400), 7777777.0)], 16):
        rent(supplier, number, day, amount)
for _ in range(3):
    for move in env["account.move"].search([("company_id", "=", company_ids[0]), ("id", "not in", seeded["leave"])], order="id"):
        if rng.random() < 0.4:
            press(move)


def press_payment(payment):
    own = payment.with_context(allowed_company_ids=company_ids)
    known = [(name, context) for name, _, context, _ in buttons_of(own) if name in OF_PAYMENT]
    if known:
        name, context = rng.choice(known)
        opened["payment", name] += 1
        attempt(lambda: getattr(own.with_context(**context), name)() or True, "pressed", ["press", {"payment": payment.id}, name])


for _ in range(3):
    for payment in env["account.payment"].search([("company_id", "=", company_ids[0])], order="id"):
        press_payment(payment)
print("PRESSED", dict(opened))
