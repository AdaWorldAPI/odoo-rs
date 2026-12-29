"""Compares vendor/python/lxml_small.py with lxml, on HTML put together by chance,
and writes what Odoo makes of some of it as plain text: tests/fixtures/plain.ndjson.

usage: lxml_small.py <odoo checkout> <messages, as tests/fixtures/said.ndjson> [how many] [seed]     (stdout)

Exits 1 on a difference. What the small one refuses is counted.
"""
import collections
import importlib.util
import json
import pathlib
import random
import sys
import types

source, messages, count, seed = (sys.argv[1:] + ["30000", "1"][len(sys.argv) - 3:])[:4]
sys.path.insert(0, source)
import odoo.init  # noqa: E402, F401
from lxml import etree  # noqa: E402
from odoo.tools.mail import html2plaintext  # noqa: E402


class Refused(Exception):
    pass


def refused(what):
    raise Refused(what)


sys.modules["odoo_rs"] = types.SimpleNamespace(refused=refused)
where = pathlib.Path(__file__).parents[2] / "vendor/python/lxml_small.py"
spec = importlib.util.spec_from_file_location("lxml_small", where)
small = importlib.util.module_from_spec(spec)
spec.loader.exec_module(small)


def body(of, text):
    root = of.fromstring(text, parser=of.HTMLParser())
    return of.tostring(root.xpath("//body")[0], encoding="unicode")


draw = random.Random(int(seed))
TEXTS = ["a", "b c", " ", "\n", "  ", "\n  ", "é &amp; x", "&lt;p&gt;", "&nbsp;", "\t", "x&gt;", "it's", '"', "&euro;"]
ATTRIBUTES = ["", "", ' class="x"', ' style="color: red"', ' data-a="1 &amp; 2"', " id='q'"]
INLINE = ["b", "span", "strong", "em", "i", "u", "a", "code", "small", "s", "font"]
LINES = ["p", "h1", "h2", "h3", "h6"]
BLOCKS = ["div", "blockquote", "ul", "ol"]


def some(depth, within):
    out = ""
    for _ in range(draw.randint(0, 4)):
        if within in ("ul", "ol") and draw.random() < 0.9:
            out += draw.choice(["", " ", "\n"]) + f"<li{draw.choice(ATTRIBUTES)}>{some(depth + 1, 'li')}</li>"
            continue
        which = draw.random()
        if which < 0.4:
            out += draw.choice(TEXTS[:-1] if draw.random() < 0.97 else TEXTS)
        elif which < 0.5:
            out += draw.choice(["<br>", "<br/>", "<br />", '<img src="http://x/a.png">', '<img src="data:x"/>'])
        elif depth < 5:
            inline = (within in LINES or within in INLINE) and draw.random() < 0.95
            tag = draw.choice(INLINE if inline or which < 0.7 else LINES + BLOCKS)
            link = f' href="http://x/{draw.choice("ab")}"' if tag == "a" and draw.random() < 0.7 else ""
            out += f"<{tag}{draw.choice(ATTRIBUTES)}{link}>{some(depth + 1, tag)}</{tag}>"
    return out


counted = collections.Counter()
given = [json.loads(line)[0] for line in open(messages)] + [some(0, "body") for _ in range(int(count))]
for at, text in enumerate(given):
    if not text.strip():
        continue
    try:
        here = body(small, text)
    except Refused:
        counted["refused"] += 1
        continue
    if here != body(etree, text):
        counted["different"] += 1
        print(repr(text), repr(here), file=sys.stderr)
        continue
    counted["the same"] += 1
    if at < 2500 and len(text) < 600:
        print(json.dumps([text, html2plaintext(text)], ensure_ascii=False))
print(dict(counted), file=sys.stderr)
sys.exit(bool(counted["different"]))
