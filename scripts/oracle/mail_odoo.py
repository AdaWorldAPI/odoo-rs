# Makes the mail that every move is sent with through Odoo, for
# document_parity.sh. DOCUMENTS gets what each call gave, as Python shows it and as
# a JSON string, or null where Odoo raised, ASK what `od-edit --ask` is to be asked,
# a line for each.
#
# Run through `odoo-bin shell`. The calls are those of `account.move.send`: what is
# asked of the template is asked as `_get_mail_default_field_value_from_template`
# does.
import itertools
import json
import os

from odoo import models

FIELDS = {"subject": {}, "email_from": {}, "reply_to": {}, "body_html": {"options": {"post_process": True}}}


def encoded(value):
    if isinstance(value, models.BaseModel):
        return {"records": [value._name, value.ids]}
    if isinstance(value, dict):
        return {"dict": [[key, encoded(v)] for key, v in value.items()]}
    return value


with open(os.environ["DOCUMENTS"], "w") as gave, open(os.environ["ASK"], "w") as asked:

    def ask(records, name, context, **given):
        try:
            with env.cr.savepoint():
                got = getattr(records.with_context(**context), name)(**given)
            said = repr(got)
        except Exception as e:
            print("RAISED", name, given, repr(e)[:200])
            got = said = None
        gave.write(json.dumps(said) + "\n")
        on = {"company": context["allowed_company_ids"][0], "context": {key: v for key, v in context.items() if key != "allowed_company_ids"}}
        asked.write(json.dumps([f"{records._name}.{name}", records.ids, {key: encoded(v) for key, v in given.items()}, on]) + "\n")
        return got

    for move in env["account.move"].search([], order="id"):
        context = {"allowed_company_ids": move.company_id.ids}
        template = move.with_context(**context)._get_mail_template().sudo()
        lang = (ask(template, "_render_lang", context, res_ids=move.ids) or {}).get(move.id)
        for field, options in FIELDS.items():
            ask(template, "_render_field", {**context, "lang": lang}, field=field, res_ids=move.ids, **options)
        ask(env["account.move.send"], "_get_default_mail_partner_ids", context, move=move, mail_template=template, mail_lang=lang)
    # Each template in each language, whatever the moves of this database are.
    moves = env["account.move"].search([("move_type", "!=", "entry")], order="id")
    turns = itertools.cycle(moves)
    for key in ("invoice", "credit_note", "self_billing_invoice", "self_billing_credit_note"):
        template = env.ref(f"account.email_template_edi_{key}").sudo()
        # Without a move for a mail there is none to compare.
        for (lang, _), move in zip(env["res.lang"].get_installed(), turns):
            for field in ("subject", "body_html"):
                context = {"allowed_company_ids": move.company_id.ids, "lang": lang}
                ask(template, "_render_field", context, field=field, res_ids=move.ids, **FIELDS[field])
