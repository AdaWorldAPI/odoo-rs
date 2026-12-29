# Gives the moves of a database customers in every language that Odoo has, for
# document_parity.sh: a copy of the customer of the move, by turns. Both sides
# get the database so.
#
# Run through `odoo-bin shell`.
languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([])._update_translations(languages)
env.flush_all()
moves = env["account.move"].search([("partner_id", "!=", False)], order="id")
for number, move in enumerate(moves):
    partner = move.partner_id.copy({"lang": languages[number % len(languages)], "name": move.partner_id.name})
    env.flush_all()
    # Odoo keeps a posted move from another customer.
    env.cr.execute("UPDATE account_move SET partner_id = %s WHERE id = %s", [partner.id, move.id])
env.cr.commit()
print("LANGUAGES", len(languages), "MOVES", len(moves))
