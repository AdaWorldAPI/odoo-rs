# Posts the plan with Odoo; one JSON object per entry on lines `RESULT {...}`.
# Run through `odoo-bin shell`; PLAN is the file with the plan.
import json
import os

for label, ids in json.load(open(os.environ["PLAN"])):
    if label.startswith("unsupported: "):  # od-posting must refuse these
        continue
    moves = env["account.move"].browse(ids)
    company = moves.company_id
    moves = moves.with_context(allowed_company_ids=company.ids)
    try:
        moves.action_post()
        env.cr.commit()
        result = {"ok": True, "names": moves.mapped("name")}
    except Exception as e:  # the refusal is the observation
        env.cr.rollback()
        env.invalidate_all()
        result = {"ok": False, "error": type(e).__name__, "message": str(e)}
    print("RESULT " + json.dumps({"label": label, "ids": ids, **result}))
