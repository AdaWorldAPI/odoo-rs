"""What Odoo makes of a text with addresses of mail (`email_split_tuples`) and of a website
(`_clean_website` of a contact), for a test of od-invoice: of pieces of them put together
by chance, the good ones and the others.

usage: python scripts/oracle/text_answers.py <odoo>     with the Python that runs Odoo
"""
import json
import pathlib
import random
import sys

sys.path.insert(0, sys.argv[1])
from odoo.addons.base.models.res_partner import ResPartner
from odoo.tools.mail import email_split_tuples

fixtures = pathlib.Path(__file__).resolve().parents[2] / "crates/od-invoice/tests/fixtures"
draw = random.Random(1)
MAIL = ["a@example.com", "anna", "Müller", "no address", "@", "<", ">", "<a@b.de>", '"', '"Anna, B."', "(c)", "(", ")", ",", ";", ":", "\\", "[1.2.3.4]", " ", " ", ".", "\n", "x.y@z", "@a,@b:c@d", "é@ü.de"]
WEB = ["http", "https", "HTTP", "ftp", "mailto", ":", "//", "/", "example.com", "www.example.com", "[::1]", ":80", ":x", "?", "a=b", "#", "é", " ", "@", "\\", "%20", "a.b", "1", "[", "]", ";p"]


def texts(pieces, given):
    made = ["".join(draw.choice(pieces) for _ in range(draw.choice([1, 2, 3, 4, 5, 7]))) for _ in range(1500)]
    return dict.fromkeys([*given, *made])


def write(name, answer, all_texts):
    with open(fixtures / name, "w") as f:
        for text in all_texts:
            try:
                given = [answer(text)]
            except Exception:
                given = "raises"
            f.write(json.dumps([text, given], ensure_ascii=False) + "\n")


write("addresses.ndjson", email_split_tuples, texts(MAIL, ["", "a b@c.d", 'Name <a@b.c>, "B" <b@c.d>', "x: a@b.c;", "a <b@c.d>>"]))
write("websites.ndjson", lambda text: ResPartner._clean_website(None, text), texts(WEB, ["", "example.com", "//x/y", "https://example.com/a?b=c#d"]))
