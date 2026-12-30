# How the web client fills in the window in which Odoo asks how a move is paid. Run
# by pay_odoo.py and press.py, whose names it uses.
import ast

from odoo.tools.safe_eval import safe_eval

REGISTER = "account.payment.register"
# Whoever pays may not read views.
view = env(su=True).ref("account.view_account_payment_register_form")._get_combined_arch()
Register = env[REGISTER]
# As the client asks for the fields of the view, to which Odoo adds those that only
# its conditions have.
conditions = [node.get(of) for node in view.iter() for of in ("invisible", "readonly", "required") if node.get(of)]
spec = {
    name: {"fields": {"display_name": {}}} if Register._fields[name].type == "many2one" else {}
    for name in dict.fromkeys(
        [node.get("name") for node in view.iter("field")]
        + [n.id for test in conditions for n in ast.walk(ast.parse(" ".join(test.split()), mode="eval")) if isinstance(n, ast.Name)]
    )
}


def state(values):
    """ What the client holds of a field, as it sends it. """
    return {k: v["id"] if isinstance(v, dict) and "id" in v else v for k, v in values.items()}


def applied(held, given):
    """ What the client holds after an answer, which it gets as JSON: to a relation
    it applies commands. """
    given = json.loads(json.dumps(given, default=str))
    for name, value in given.items():
        if Register._fields[name].type in ("many2many", "one2many"):
            ids = [] if any(c[0] in (5, 6) for c in value) else list(held.get(name, []))
            for command in value:
                if command[0] == 4:
                    ids.append(command[1])
                elif command[0] in (2, 3):
                    ids.remove(command[1])
                elif command[0] == 6:
                    ids += command[2]
            value = ids
        held[name] = value
    return held


def sent(held):
    return {k: [[4, i] for i in v] if Register._fields[k].type in ("many2many", "one2many") else v for k, v in state(held).items()}


def fixed(held):
    """ The fields that nobody can change now. """
    values = dict.fromkeys(spec, False) | {k: v or False for k, v in state(held).items()}
    found = {name for name in held if Register._fields[name].readonly}
    return found | {node.get("name") for node in view.iter("field") if node.get("readonly") and safe_eval(node.get("readonly"), dict(values))}


def offered(form, held):
    """ The fields that somebody sees and can change now. """
    values = dict.fromkeys(spec, False) | {k: v or False for k, v in state(held).items()}
    seen = set()
    for node in view.iter("field"):
        around = [node, *node.iterancestors()]
        hidden = any(safe_eval(n.get("invisible"), dict(values)) for n in around if n.get("invisible"))
        if not hidden and (not node.get("groups") or form.env.user.has_groups(node.get("groups"))):
            seen.add(node.get("name"))
    return seen - fixed(held)


def changes(form, held):
    """ What somebody may do in the form. """
    amount = held.get("amount") or 0.0
    accounts = env["account.account"].search([("company_ids", "in", form.env.company.ids), ("account_type", "in", ("expense", "income"))], limit=4).ids
    currencies = env["res.currency"].search([], limit=4).ids
    yield {"amount": round(amount * rng.choice([0.25, 0.5, 0.99, 1.1]), 2)}
    yield {"payment_date": rng.choice(["2024-02-01", "2024-05-20", "2026-12-01", "2027-02-01"])}
    yield {"communication": rng.choice(["Paid", False])}
    if held.get("available_journal_ids"):
        yield {"journal_id": rng.choice(held["available_journal_ids"])}
    if currencies:
        yield {"currency_id": rng.choice(currencies)}
    yield {"payment_difference_handling": rng.choice(["open", "reconcile"])}
    if accounts:
        yield {"writeoff_account_id": rng.choice(accounts)}
    yield {"writeoff_label": rng.choice(["Bank fees", "Discount"])}
    if held.get("available_payment_method_line_ids"):
        yield {"payment_method_line_id": rng.choice(held["available_payment_method_line_ids"])}


def of_client(held):
    """ What the client sends to make the wizard: nothing that nobody can change,
    unless the view says so. """
    kept = {node.get("name") for node in view.iter("field") if node.get("force_save") == "1"}
    return {k: v for k, v in sent(held).items() if k in kept or k not in fixed(held)}


def fill_in(form, steps):
    """ Open the window, change some fields and pay. `steps` gets the changes. """
    held = applied({}, form.onchange({}, [], spec)["value"])
    # What becomes of a difference is asked only when there is one.
    late = ("payment_difference_handling", "writeoff_account_id", "writeoff_label")
    for _ in range(rng.choice([0, 1, 2, 3, 5])):
        may = offered(form, held)
        some = [change for change in changes(form, held) if set(change) <= may and any(state(held).get(k) != v for k, v in change.items())]
        if not some:
            break
        seldom = [change for change in some if set(change) <= set(late)]
        change = rng.choice(seldom if seldom and rng.random() < 0.7 else some)
        steps.append(change)
        held.update(change)
        held = applied(held, form.onchange(sent(held), list(change), spec).get("value", {}))
    form.create(of_client(held)).action_create_payments()
