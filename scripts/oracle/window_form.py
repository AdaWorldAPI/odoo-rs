# How the web client fills in the windows in which Odoo asks how a move is paid, how it
# is reversed and how an invoice is sent. Run by window_odoo.py, press.py and
# send_odoo.py, whose names it uses.
import ast

from odoo.tools.safe_eval import safe_eval

REGISTER, REVERSAL, SENDING = "account.payment.register", "account.move.reversal", "account.move.send.wizard"


def of_payment(form, held):
    """ What somebody may change in the window of a payment. """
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


def of_reversal(form, held):
    """ What somebody may change in the window of a credit note. """
    yield {"reason": rng.choice(["Wrong price", "Falsche Menge & <mehr>", False])}
    # One to come is not posted yet.
    yield {"date": rng.choice(["2024-02-01", "2024-05-20", "2026-12-01", "2027-06-01"])}
    if held.get("available_journal_ids"):
        yield {"journal_id": rng.choice(held["available_journal_ids"])}


def of_sending(form, held):
    """ What somebody may change in the window of an invoice that is sent. """
    ways = held["sending_method_checkboxes"]
    if ways:
        way = rng.choice(list(ways))
        yield {"sending_method_checkboxes": {**ways, way: {**ways[way], "checked": not ways[way]["checked"]}}}
    yield {"subject": rng.choice(["Your invoice", "Ihre Rechnung & <mehr>", "é €"])}
    customer = form.env["account.move"].browse(state(held)["move_id"]).commercial_partner_id
    known = sorted({*held.get("mail_partner_ids", []), *form.env["res.partner"].search([("id", "child_of", customer.id), ("email", "!=", False)]).ids})
    if known:
        yield {"mail_partner_ids": sorted(rng.sample(known, rng.randint(1, len(known))))}
    if held.get("available_pdf_report_ids"):
        yield {"pdf_report_id": rng.choice(held["available_pdf_report_ids"])}


def as_step(change):
    """ A change as od-edit takes it: of boxes those that are ticked. """
    return {k: [key for key, of in v.items() if of["checked"]] if k.endswith("_checkboxes") else v for k, v in change.items()}


class Window:
    """ A window by its view. `changes` says what somebody may do there, and `late`
    are the fields that are there seldom. """
    def __init__(self, model, view, changes, late=()):
        self.model, self.changes, self.late = env[model], changes, late
        # Whoever pays may not read views.
        self.view = env(su=True).ref(view)._get_combined_arch()
        # As the client asks for the fields of the view, to which Odoo adds those that
        # only its conditions have.
        conditions = [node.get(of) for node in self.view.iter() for of in ("invisible", "readonly", "required") if node.get(of)]
        names = [node.get("name") for node in self.view.iter("field")]
        names += [name for test in conditions for name in self.named(test)]
        # And what says which records a relation offers.
        domains = [self.model._fields[name].get_description(env, ["domain"]).get("domain") for name in dict.fromkeys(names)]
        names += [name for domain in domains if isinstance(domain, str) for name in self.named(domain) if name in self.model._fields]
        self.spec = {name: {"fields": {"display_name": {}}} if self.kind(name) == "many2one" else {} for name in dict.fromkeys(names)}

    @staticmethod
    def named(python):
        return [n.id for n in ast.walk(ast.parse(" ".join(python.split()), mode="eval")) if isinstance(n, ast.Name)]

    def kind(self, name):
        return self.model._fields[name].type

    def applied(self, held, given):
        """ What the client holds after an answer, which it gets as JSON: to a relation
        it applies commands. """
        given = json.loads(json.dumps(given, default=str))
        for name, value in given.items():
            if self.kind(name) in ("many2many", "one2many"):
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

    def sent(self, held):
        return {k: [[4, i] for i in v] if self.kind(k) in ("many2many", "one2many") else v for k, v in state(held).items()}

    def values(self, held):
        """ What the conditions of the view are about. """
        values = dict.fromkeys(self.spec, False) | {k: v or False for k, v in state(held).items()}
        # The client finds nothing in what is no list.
        return {k: v or [] if self.kind(k) == "json" else v for k, v in values.items()}

    def fixed(self, held):
        """ The fields that nobody can change now. """
        values = self.values(held)
        found = {name for name in held if self.model._fields[name].readonly}
        return found | {node.get("name") for node in self.view.iter("field") if node.get("readonly") and safe_eval(node.get("readonly"), dict(values))}

    def is_hidden(self, node, held):
        values = self.values(held)
        return any(safe_eval(n.get("invisible"), dict(values)) for n in (node, *node.iterancestors()) if n.get("invisible"))

    def offered(self, form, held):
        """ The fields that somebody sees and can change now. """
        seen = {
            node.get("name") for node in self.view.iter("field")
            if not self.is_hidden(node, held) and (not node.get("groups") or form.env.user.has_groups(node.get("groups")))
        }
        return seen - self.fixed(held)

    def buttons(self, held):
        """ The methods of the buttons that it has now. """
        return [node.get("name") for node in self.view.iter("button") if node.getparent().tag == "footer" and node.get("type") == "object" and not self.is_hidden(node, held)]

    def of_client(self, held):
        """ What the client sends to make the wizard: nothing that nobody can change,
        unless the view says so. """
        kept = {node.get("name") for node in self.view.iter("field") if node.get("force_save") == "1"}
        return {k: v for k, v in self.sent(held).items() if k in kept or k not in self.fixed(held)}

    def fill_in(self, context, filled):
        """ Open the window, change some fields and press one of its buttons. `filled`
        gets the changes and the method. """
        form = self.model.with_context(**context)
        held = self.applied({}, form.onchange({}, [], self.spec)["value"])
        for _ in range(rng.choice([0, 1, 2, 3, 5])):
            may = self.offered(form, held)
            some = [change for change in self.changes(form, held) if set(change) <= may and any(state(held).get(k) != v for k, v in change.items())]
            if not some:
                break
            seldom = [change for change in some if set(change) <= set(self.late)]
            change = rng.choice(seldom if seldom and rng.random() < 0.7 else some)
            filled["steps"].append(as_step(change))
            held.update(change)
            held = self.applied(held, form.onchange(self.sent(held), list(change), self.spec).get("value", {}))
        filled["does"] = rng.choice(self.buttons(held))
        return getattr(form.create(self.of_client(held)), filled["does"])()


def state(values):
    """ What the client holds of a field, as it sends it. """
    return {k: v["id"] if isinstance(v, dict) and "id" in v else v for k, v in values.items()}


def context_of(move, window):
    """ What the client adds to the context of a button for the window that it opens. """
    own = window.get("context") or {}
    own = safe_eval(own) if isinstance(own, str) else own
    return {"active_model": move._name, "active_id": move.id, "active_ids": move.ids, **own}


WINDOWS = {
    # What becomes of a difference is asked only when there is one.
    REGISTER: Window(REGISTER, "account.view_account_payment_register_form", of_payment, ("payment_difference_handling", "writeoff_account_id", "writeoff_label")),
    REVERSAL: Window(REVERSAL, "account.view_account_move_reversal", of_reversal),
    SENDING: Window(SENDING, "account.account_move_send_wizard_form", of_sending),
}
