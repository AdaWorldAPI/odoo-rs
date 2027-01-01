# Sends the posted invoices of a database through Odoo, a transaction each, and prints
# each as od-edit takes it, after `EDIT `, with Odoo's message as one item more when it
# refused it.
#
# Run through `odoo-bin shell`. SEND_SEED is the seed, SEND_USER the id of who sends.
# An invoice of a French company is left out: Odoo says there which addon the company
# needs for the network of its country, and that is not compiled.
# Nothing is sent: a mail stays in Odoo's queue. A PDF is not made either: the one that
# stands for it has only the files that Odoo puts into it. That what is printed is the
# document is for DOCUMENT_PDF of document_parity.sh.
import collections
import json
import os
import random

from odoo.exceptions import UserError, ValidationError

SMALL = (
    b"%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n"
    b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << >> >>\nendobj\nxref\n0 4\n0000000000 65535 f \n"
    b"0000000009 00000 n \n0000000058 00000 n \n0000000115 00000 n \ntrailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n202\n%%EOF\n"
)
Report, Mail = type(env["ir.actions.report"]), type(env["mail.mail"])
Report._run_wkhtmltopdf = lambda self, bodies, **given: SMALL
Report.get_wkhtmltopdf_state = lambda self: "ok"
Mail.send_after_commit = lambda self: None

rng = random.Random(int(os.environ["SEND_SEED"]))
env = env(user=int(os.environ["SEND_USER"]))
env = env(context=dict(env["res.users"].context_get()))
counts = collections.Counter()
exec(open(os.path.join(os.environ["ORACLE"], "form_buttons.py")).read())
exec(open(os.path.join(os.environ["ORACLE"], "window_form.py")).read())
SEND = "action_invoice_sent"


def sequences(before=None):
    """ How far every sequence is, or those that moved set back to that. """
    env.cr.execute("SELECT string_agg(format('SELECT %L, last_value, is_called FROM %I', sequencename, sequencename), ' UNION ALL ') FROM pg_sequences WHERE schemaname = current_schema")
    env.cr.execute(env.cr.fetchone()[0])
    now = {name: state for name, *state in env.cr.fetchall()}
    for name in before or ():
        if now[name] != before[name]:
            env.cr.execute("SELECT setval(%s, %s, %s)", (name, *before[name]))
    return now


def attempt(act, printed):
    """ Do it in a transaction of its own. `printed` is it for od-edit. """
    before = sequences()
    env.invalidate_all()
    try:
        act()
        env.flush_all()
        env.cr.commit()
        env.registry.signal_changes()
        why = []
    except (UserError, ValidationError) as e:
        env.cr.rollback()
        env.registry.reset_changes()
        env.invalidate_all()
        # A sequence does not roll back.
        sequences(before)
        env.cr.commit()
        why = [str(e)]
    print("EDIT " + json.dumps([*printed, *why]))
    counts["refused" if why else "done", printed[0]] += 1
    return not why


def send(move):
    """ Press the button, fill in the window that it opens and press what that has. Says
    whether there is such a button. """
    own = move.with_context(allowed_company_ids=move.company_id.ids)
    found = [context for name, _, context, _ in buttons_of(own) if name == SEND]
    if not found:
        return False
    filled = {"steps": [], "does": None}

    def act():
        window = getattr(own.with_context(**found[0]), SEND)()
        if window["res_model"] == "base.document.layout":
            # What comes after the layout of the documents is chosen.
            window = window["context"]["report_action"]
        WINDOWS[window["res_model"]].fill_in({**own.env.context, **found[0], **context_of(own, window)}, filled)

    attempt(act, ["press", move.id, SEND, filled])
    return True


for move in env["account.move"].sudo().search([("move_type", "!=", "entry"), ("state", "=", "posted"), ("company_id.account_fiscal_country_id.code", "!=", "FR"), *([] if env.su else [("company_id", "in", env.user.company_ids.ids)])], order="id"):
    move = move.sudo(False)
    # Some a second time, when the PDF is there.
    for _ in range(rng.choice([1, 1, 1, 2])):
        if not send(move):
            counts["without the button"] += 1
    # What was sent of it goes with it.
    own = move.with_context(allowed_company_ids=move.company_id.ids)
    if rng.random() < 0.2 and attempt(own.button_draft, ["reset", move.ids]) and rng.random() < 0.7:
        attempt(own.unlink, ["unlink", move.ids])
print("SENT", dict(counts))
