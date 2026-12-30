# Which records each user finds in Odoo: a search without a condition for every model of
# the list, so that what is left out is left out by an access rule or by `active`.
#
# Run through `odoo-bin shell`. RULES_MODELS is a file with a model per line. First users
# are made who differ in what they may do; that is kept. Then one line per question after
# `RULE `: the user, the company, the model and the ids, or what was raised.
import json
import os

from odoo.fields import Command
from odoo.tools import mute_logger

env = env(context=dict(env.context, no_reset_password=True, tracking_disable=True))
company = env.ref("base.main_company")
companies = env["res.company"].search([], limit=3)
# Somebody with moves of their own, for the user of the portal.
customer = env["account.move"].search([("partner_id", "!=", False), ("state", "=", "posted")], limit=1).partner_id
users = env["res.users"].browse([2, 3])
kinds = {
    "employee": (["base.group_user"], company),
    "reader": (["account.group_account_readonly"], company),
    "biller": (["account.group_account_invoice"], company),
    "accountant": (["account.group_account_user"], company),
    "adviser": (["account.group_account_manager"], companies),
    "keeper": (["base.group_erp_manager"], company),
    "portal": (["base.group_portal"], company),
}
for name, (groups, of) in kinds.items():
    values = {
        "name": name, "login": f"rules-{name}", "company_id": of[:1].id, "company_ids": [Command.set(of.ids)],
        "group_ids": [Command.set([env.ref(group).id for group in groups])],
    }
    if name == "portal" and customer:
        values["partner_id"] = customer.id
    users |= env["res.users"].create(values)
env.cr.commit()

models = [m for m in open(os.environ["RULES_MODELS"]).read().split() if m in env]
models = [m for m in models if not env[m]._abstract and not env[m]._transient]
for user in users:
    for of in user.company_ids:
        for model in models:
            env.invalidate_all()
            asked = env[model].with_user(user).with_context(allowed_company_ids=[of.id])
            try:
                with env.cr.savepoint(), mute_logger("odoo.sql_db", "odoo.addons.base.models.ir_model"):
                    said = asked.search([]).ids
            except Exception as e:
                said = type(e).__name__
            print("RULE " + json.dumps([user.id, of.id, model, said]), flush=True)
