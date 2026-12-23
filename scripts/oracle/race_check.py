# Odoo's own integrity check, plus gaps and duplicates, after the race.
for code in ("RCH", "RCP"):
    journal = env["account.journal"].search([("code", "=", code), ("company_id", "=", env.company.id)])
    moves = env["account.move"].search([("journal_id", "=", journal.id)], order="sequence_number")
    numbers = moves.filtered(lambda m: m.state == "posted").mapped("sequence_number")
    print(code, "moves", len(moves), "posted", len(numbers), "gapless", numbers == list(range(1, len(numbers) + 1)), "hashed", len(moves.filtered("inalterable_hash")), "gap flags", len(moves.filtered("made_sequence_gap")))
user = env.ref("base.user_admin")
user.group_ids += env.ref("account.group_account_manager") + env.ref("account.group_account_user")  # not committed
report = env.company.with_user(user)._check_hash_integrity()
for r in report["results"]:
    if "RCH" in str(r.get("journal_name")):
        print({k: str(v) for k, v in r.items() if v and k in ("status", "msg_cover", "first_move_name", "last_move_name")})
