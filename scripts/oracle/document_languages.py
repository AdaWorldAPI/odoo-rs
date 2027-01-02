# Gives the moves and payments of a database customers in every language that Odoo has, for
# document_parity.sh: a copy of the customer of the move, by turns. Whoever sells
# gets a signature with addresses on this server, which a mail makes whole ones.
# Both sides get the database so.
#
# Run through `odoo-bin shell`.
import os

languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([])._update_translations(languages)
env["res.users"].search([]).signature = '<p>Regards, <a href="/contact//us?from=mail#top">us</a> <img src="/web/image/1"></p>'
env.flush_all()
moves = env["account.move"].search([("partner_id", "!=", False)], order="id")
for number, move in enumerate(moves):
    partner = move.partner_id.copy({"lang": languages[number % len(languages)], "name": move.partner_id.name})
    env.flush_all()
    # Odoo keeps a posted move from another customer.
    env.cr.execute("UPDATE account_move SET partner_id = %s WHERE id = %s", [partner.id, move.id])
# The payments get theirs from the other end of the languages, where their receipts are
# compared. An invoice shows nothing of them.
payments = env["account.payment"]
if os.environ.get("DOCUMENT_RECEIPTS"):
    payments = payments.search([("partner_id", "!=", False)], order="id")
for number, payment in enumerate(payments):
    partner = payment.partner_id.copy({"lang": languages[-1 - number % len(languages)], "name": payment.partner_id.name})
    env.flush_all()
    env.cr.execute("UPDATE account_payment SET partner_id = %s WHERE id = %s", [partner.id, payment.id])
# The flag of a language is a file, and the filestore that was given may be
# that of another copy of the database. No document has one in it.
env.cr.execute("SELECT id, store_fname FROM ir_attachment WHERE res_model = 'res.lang' AND store_fname IS NOT NULL")
files = env["ir.attachment"]
lost = [number for number, name in env.cr.fetchall() if not os.path.exists(files._full_path(name))]
env.cr.execute("DELETE FROM ir_attachment WHERE id = ANY(%s)", [lost])
env.cr.commit()
print("LANGUAGES", len(languages), "MOVES", len(moves), "PAYMENTS", len(payments), "FLAGS WITHOUT A FILE", len(lost))
