# What tells somebody that a move is theirs, as Odoo makes it and as its message keeps
# it: tests/fixtures/assigned.ndjson. Run through `odoo-bin shell`; nothing is committed.
import json
from types import SimpleNamespace

languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([])._update_translations(languages, True)
env.flush_all()
env.registry.clear_all_caches()
field = env["mail.message"]._fields["body"]
NAMES = ["Mitchell Admin", "Zoé & <b>Co</b>", "\"A\" 'b'", "> x", "a\n-- \nb", "a -- b", "50\xa0%", "javascript:x"]
seen = set()
for language in languages:
    qweb = env["ir.qweb"].with_context(lang=language)
    for name in NAMES:
        user = SimpleNamespace(name=name)
        user.sudo = lambda user=user: user
        move = SimpleNamespace(user_id=user, display_name=f"Draft Invoice (* 7) ({name})")
        made = str(qweb._render("mail.message_user_assigned", {"object": move, "model_description": "Journal Entry"}, minimal_qcontext=True))
        if made not in seen:
            seen.add(made)
            print("SAID " + json.dumps([made, str(field.convert_to_cache(made, env["mail.message"]))], ensure_ascii=False))
env.cr.rollback()
