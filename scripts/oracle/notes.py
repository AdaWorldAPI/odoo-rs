"""What Odoo keeps of a note, for od-invoice's tests/fixtures/notes.ndjson.

usage: notes.py <odoo checkout> <count> <seed>

Each line is a document and the text that Odoo's cleaning of a field like
`account.move.narration` makes of the HTML for it. Needs Odoo's Python
environment, and no database.
"""
import json
import os
import random
import sys

sys.path.insert(0, sys.argv[1])
from odoo.tools.mail import html_sanitize  # noqa: E402

exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "note_html.py")).read())
# As `fields.Html` has them when nothing else is said.
FIELD = {"silent": False, "sanitize_tags": True, "sanitize_attributes": True, "sanitize_style": False, "sanitize_form": True, "sanitize_conditional_comments": True, "output_method": "html", "strip_style": False, "strip_classes": False}
PARTS = ["Net 30 days", "a", "B", " ", "  ", "&", "<", ">", '"', "'", "é", "ß", "€", "😀", "\xa0", "-", "--", "- ", ".", ":", "/", "https://example.com/?a=1&b=2", "<b>bold</b>", "&amp;", "&#65;", "\t", "0", "%", "a@example.com", ";", "\u200b", "\u2028", "\x7f", "\u00ad", "\\", "{", "*", "Zahlbar innerhalb von 14 Tagen", "見積書"]


def texts(rng):
    return "".join(rng.choice(PARTS) for _ in range(rng.choice([0, 1, 1, 2, 3, 5, 9])))


rng = random.Random(int(sys.argv[3]))
for _ in range(int(sys.argv[2])):
    document = note_document(rng, texts)
    print(json.dumps({"document": document, "kept": str(html_sanitize(note_html(document), **FIELD))}, ensure_ascii=False))
