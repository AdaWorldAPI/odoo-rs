# Read by buttons_odoo.py and edit_odoo.py: which buttons the form of a move has,
# or that of a payment.
import ast

from lxml import etree

from odoo.tools.safe_eval import safe_eval


VIEWS = {"account.move": "account.view_move_form", "account.payment": "account.view_account_payment_form"}


def buttons_of(move):
    """ As the web client has them: the view as Odoo gives it to the user, which
    leaves out what the user's groups do not see, and each condition evaluated on
    what the user reads of the move. """
    form = etree.fromstring(move.get_view(move.env.ref(VIEWS[move._name]).id, "form")["arch"])
    buttons = [(b, " ".join((b.get("invisible") or "False").split())) for b in form.iterfind(".//header//button[@type='object']")]
    names = {node.id for _, unless in buttons for node in ast.walk(ast.parse(unless, mode="eval")) if isinstance(node, ast.Name)}
    [values] = move.read(sorted(names), load=None)
    return [(b.get("name"), b.get("string"), ast.literal_eval(b.get("context") or "{}"), b.get("confirm") or "") for b, unless in buttons if not safe_eval(unless, dict(values))]
