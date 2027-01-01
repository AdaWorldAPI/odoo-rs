# What Odoo keeps of a message of the chatter: tests/fixtures/said.ndjson.
#
# The messages are of the shapes that Odoo's own methods make: an escaped text,
# links as `_get_html_link` writes them, a line break, and the frame of a
# message that a record is created with. Each line is the text and what cleaning leaves of it.
#
# usage: SAID_OUT=<file> odoo-bin shell -d <database> < said.py
import json
import os
import random

from markupsafe import Markup, escape
from odoo.tools.translate import code_translations

random.seed(int(os.environ.get("SAID_SEED", "7")))
field = env["mail.message"]._fields["body"]
none = env["mail.message"].browse()
WORDS = ["Invoice", "created", "It's", "a & b", "<b>", '"x"', "1 < 2", "caf\u00e9", "\u00a0", "  ", "\n", "\t", "#801", "50 %", "x>y", "&amp;", "'", "\u20ac 5", ""]
MODELS = ["account.move", "account.move.line", "res.partner", "account.payment"]


def text():
    return "".join(random.choice(WORDS) + random.choice(["", " "]) for _ in range(random.randint(0, 4)))


def link():
    model, number = random.choice(MODELS), random.randint(1, 99999)
    return Markup("<a href=# data-oe-model='%s' data-oe-id='%s'>%s</a>") % (model, number, text())


def message():
    kind = random.randint(0, 9)
    if kind == 0:
        return Markup('<div summary="o_mail_notification"><p>%s</p></div>') % text()
    if kind < 4:
        return escape(text())
    parts = [random.choice([link, text, text, link, lambda: Markup("<br/>")])() for _ in range(random.randint(1, 4))]
    return Markup("%s" * len(parts)) % tuple(parts)


with open(os.environ["SAID_OUT"], "w", encoding="utf-8") as out:
    seen = set()
    while len(seen) < int(os.environ.get("SAID_COUNT", "900")):
        given = str(message())
        if given in seen:
            continue
        seen.add(given)
        kept = str(field.convert_to_column(Markup(given), none) or "")
        out.write(json.dumps([given, kept], ensure_ascii=False) + "\n")
    # What the window of a payment says of instalments, in every language.
    hint = env["account.payment.register"]._fields["installments_switch_html"]
    button = {"btn_start": Markup('<span class="installments_switch_button btn btn-link p-0 align-baseline">'), "btn_end": Markup("</span>")}
    full = "Consider paying the %(btn_start)sfull amount%(btn_end)s."
    for lines in [
        ("This is the full amount.", "Consider paying the amount with %(btn_start)searly payment discount%(btn_end)s instead."),
        ("This is the full amount.", "Consider paying in %(btn_start)sinstallments%(btn_end)s instead."),
        ("This is the overdue amount.", full),
        ("This is the next unreconciled installment.", full),
        ("Total for the installments before %(date)s.", full),
    ]:
        for language in sorted(env["res.lang"].with_context(active_test=False).search([]).mapped("code")):
            known = code_translations.get_python_translations("account", language)
            given = str(Markup("<br/>").join(known.get(line, line).replace("%(date)s", "02/01/2027") for line in lines) % button)
            kept = str(hint.convert_to_column(Markup(given), env["account.payment.register"].browse()) or "")
            assert kept == str(field.convert_to_column(Markup(given), none))
            if given not in seen:
                seen.add(given)
                out.write(json.dumps([given, kept], ensure_ascii=False) + "\n")
    # What a field of a partner was and is, as account_peppol writes it.
    partner = type(env["res.partner"])
    labels = [label for _, label in partner._fields["peppol_verification_state"].selection]
    for old, new in [(old, new) for old in [False, *labels] for new in labels if old != new]:
        for company in ["Firma", "A & <b> 'c' \"d\"", "-- x", "a) (b", "caf\u00e9\u00a0", "> e", "", "North\nBranch", " x \n  y "]:
            given = []
            one = type("", (), {"_fields": partner._fields, "_message_log": lambda self, body: given.append(str(body))})()
            states = {label: state for state, label in partner._fields["peppol_verification_state"].selection}
            partner._log_verification_state_update(one, type("", (), {"display_name": company})(), old and states[old], states[new])
            kept = str(field.convert_to_column(Markup(given[0]), none) or "")
            out.write(json.dumps([given[0], kept], ensure_ascii=False) + "\n")
print("SAID", len(seen))
