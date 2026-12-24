# Posts the plan with Odoo; one line `EDIT ["post", ids]` for each entry, with
# the message at the end when Odoo refused it.
# Run through `odoo-bin shell`; PLAN is the file with the plan.
import json
import os

for _label, ids in json.load(open(os.environ["PLAN"])):
    moves = env["account.move"].browse(ids)
    company = moves.company_id
    moves = moves.with_context(allowed_company_ids=company.ids)
    try:
        moves.action_post()
        env.cr.commit()
        refused = []
    except Exception as e:  # the refusal is the observation
        env.cr.rollback()
        env.invalidate_all()
        refused = [str(e)]
    print("EDIT", json.dumps(["post", ids, *refused]))
