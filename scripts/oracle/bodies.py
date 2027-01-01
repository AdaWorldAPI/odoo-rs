"""What the form that sends a mail keeps of its text: tests/fixtures/bodies.ndjson.

usage: bodies.py <odoo checkout> <what mail_odoo.py asked> <what it got>     (stdout)

First the texts that Odoo's templates make for the moves of a database, one of
each shape and language, then texts put together of the same pieces by chance.
Each line has a text, what Odoo's cleaning leaves of it in the form, and what the message
keeps that it is sent as.
"""
import json
import random
import re
import sys

source, asked, gave = sys.argv[1:]
sys.path.insert(0, source)
import odoo.init  # noqa: E402, F401
from markupsafe import Markup  # noqa: E402
from odoo.tools.mail import html_sanitize  # noqa: E402

# What `sanitize="email_outgoing"` stands for, which the field has.
OUTGOING = {"sanitize_tags": False, "sanitize_attributes": False, "sanitize_conditional_comments": False, "output_method": "xml"}
# A field for HTML cleans all of it, as that of a message does. What html_sanitize() does
# without being told is less.
MESSAGE = {"sanitize_attributes": True, "sanitize_style": True}


def write(text):
    kept = str(html_sanitize(text, silent=False, **OUTGOING))
    print(json.dumps([text, kept, str(html_sanitize(kept, silent=False, **MESSAGE))], ensure_ascii=False))


seen = set()
for question, answer in zip(open(asked), open(gave)):
    _, _, given, _ = json.loads(question)
    answer = json.loads(answer)
    if given.get("field") != "body_html" or answer is None:
        continue
    for text in eval(answer, {"Markup": Markup}).values():
        shape = tuple(re.findall(r"</?\w+|&[#\w]+;|['\"\xa0](?![^<]*>)", text))
        if shape not in seen:
            seen.add(shape)
            write(str(text))

draw = random.Random(5)
WORDS = ["a", " ", "\n", "Zoé & co", "Zoé &amp; co", "1&nbsp;€", "2\xa0€", "it&#39;s", "it's", '"b"', "&#34;", "--", "\n-- \nme", "\n> said", "x > y", "&eacute;", "\t"]
OPEN = ["<p>", '<p style="margin: 0px">', "<div>", "<span>", '<span style="color:red">', "<b>", "<strong>", '<a href="https://x.example/a?b=1&amp;c=2#d">', '<a href="javascript:x">', '<a class="gmail_quote">', "<blockquote>", '<span style="width: expression(x)">', "<ul>", "<i>"]
ALONE = ["<br/>", "<br>", '<img src="http://x.example/web/image/1">', '<img src="http://x.example/1"/>', "<hr/>", "<!-- c -->"]


# Links that read otherwise when they are decoded.
LINKS = ["?q=data%3A1", "?q=data:1", "?q=DATA%3a1", "?q=da+ta%3A1", "?q=da%20t%0Aa%3A1", "?q=da%C2%A0ta%3A1", "?q=java%C5%BFcript%3A1", "?q=l%C4%B1vescript%3A1", "?q=jscript%3A", "?q=vbscript%3A", "?q=about%3A", "?q=mocha%3A", "?q=data%253A1", "?next=https%3A%2F%2Fy.example%2F", "?q=data%3", "?q=a%3A1", "?q=database", ":8069/web?debug=1"]


def some(most):
    """Pieces that mostly end where they should."""
    out, ends = "", []
    for _ in range(draw.randint(1, most)):
        which = draw.random()
        if which < 0.4:
            # What has a rule of its own comes less often.
            out += draw.choice(WORDS[:11] if draw.random() < 0.9 else WORDS)
        elif which < 0.65:
            tag = draw.choice(OPEN[:8] if draw.random() < 0.9 else OPEN)
            out += tag
            ends.append(re.sub(r"<(\w+).*", r"</\1>", tag))
        elif which < 0.8:
            out += draw.choice(ALONE[:4] if draw.random() < 0.9 else ALONE)
        elif ends:
            out += ends.pop()
    if draw.random() < 0.95:
        out += "".join(reversed(ends))
    return out


for link in LINKS:
    for tag in ('<a href="https://x.example%s">a</a>', '<img src="https://x.example%s"/>'):
        write('<div style="margin: 0px; padding: 0px;"><p style="margin: 0px;">' + tag % (link if link[0] == ":" else "/" + link) + "</p></div>")
for _ in range(3000):
    text = '<div style="margin: 0px; padding: 0px;">' + draw.choice(["", "\n    "]) + '<p style="margin: 0px;">' + some(5)
    if draw.random() < 0.6:
        text += '<div data-o-mail-quote="1">--<br data-o-mail-quote="1"/>' + some(6) + "</div>" + draw.choice(["", "\n  ", "x"][: 2 if draw.random() < 0.95 else 3])
    text += "</p>" + draw.choice(["", "\n", "<p>b</p>"][: 2 if draw.random() < 0.9 else 3]) + "</div>" + draw.choice(["", "\n        "])
    write(text)
