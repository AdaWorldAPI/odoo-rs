"""Compares vendor/python/lxml_small.py with lxml, on HTML and XML put together by chance,
and writes what Odoo makes of some of it, as plain text and as a field of a
document: tests/fixtures/plain.ndjson.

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
from odoo.addons.base.models.ir_qweb import IrQweb  # noqa: E402
from odoo.addons.base.models.ir_qweb_fields import IrQwebFieldHtml  # noqa: E402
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


def field(of, text):
    """As `ir.qweb.field.html` does it, but for what it does to links."""
    root = of.fromstring(f"<body>{text}</body>", of.HTMLParser(encoding="utf-8"))[0]
    for element in root.iter():
        kept = dict(element.attrib)
        element.attrib.clear()
        element.attrib.update(kept)
    return of.tostring(root, encoding="unicode", method="html")


class Converter:
    """What the converter of the field asks of its environment."""
    env = {"ir.qweb": types.SimpleNamespace(_post_processing_att=lambda tag, had: IrQweb._post_processing_att(None, tag, had))}


draw = random.Random(int(seed))
TEXTS = ["a", "b c", " ", "\n", "  ", "\n  ", "é &amp; x", "&lt;p&gt;", "&nbsp;", "\t", "x&gt;", "it's", '"', "\xa0", "&euro;"]
ATTRIBUTES = ["", "", ' class="x"', ' style="color: red"', ' data-a="1 &amp; 2"', " id='q'", ' title="it\'s &quot;so&quot;"', " title='&lt;\"&gt;'", ' title="a\tb \xa0é"', ' alt=""', ' name="n é"']
LINKS = ["http://x/a", "http://x/b", "/a b?x=1&amp;y=[2]", " http://é/ü#%20", "mailto:a@b;c", "java script:x", "x&quot;y'z", "x\\^`{|}~*!$+,"]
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
            link = f' href="{draw.choice(LINKS)}"' if tag == "a" and draw.random() < 0.7 else ""
            out += f"<{tag}{draw.choice(ATTRIBUTES)}{link}>{some(depth + 1, tag)}</{tag}>"
    return out


counted = collections.Counter()
given = [json.loads(line)[0] for line in open(messages)] + [some(0, "body") for _ in range(int(count))]
for at, text in enumerate(given):
    if not text.strip():
        continue
    try:
        here = field(small, text)
    except Refused:
        counted["a field refused"] += 1
    else:
        same = here == field(etree, text)
        counted["a field the same" if same else "different"] += 1
        if not same:
            print(repr(text), repr(here), repr(field(etree, text)), file=sys.stderr)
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
        print(json.dumps([text, html2plaintext(text), IrQwebFieldHtml.value_to_html(Converter, text, {})], ensure_ascii=False))
NAMES = {None: "urn:a", "c": "urn:c", "b": "urn:b"}


def invoice(of, plan, depth=0):
    """An XML document after a plan: the tag, the attributes, the text, the tail and what
    is in it."""
    tag, attributes, text, tail, within = plan
    element = of.Element(of.QName(*tag).text, nsmap=NAMES)
    for name, value in attributes:
        element.set(name, value)
    element.text, element.tail = text, tail if depth else None
    for one in within:
        element.append(invoice(of, one, depth + 1))
    return element


def planned(depth=0):
    said = [None, "", "a", "é & <b>", ' "x" \n ', "\xa0]]>", "1 > 2"]
    tag = (draw.choice(["urn:c", "urn:b"] if depth else ["urn:a"]), draw.choice(["Signature", "ProjectReference", "ID", "Note"]))
    attributes = [(name, draw.choice(said[1:] + ["a\n\tb"])) for name in ("schemeID", "unit") if draw.random() < 0.3]
    within = [planned(depth + 1) for _ in range(draw.randint(0, 3) if depth < 4 else 0)]
    return tag, attributes, draw.choice(said), draw.choice([None, None, "\n  "]), within


def changed(of, text):
    """As Odoo puts a PDF into an electronic invoice: before one of some elements."""
    root = of.fromstring(text)
    before = [element for element in root.xpath("//*[local-name()='ProjectReference' or local-name()='Signature']") if element in list(root)]
    new = of.Element(of.QName("urn:c", "New").text, nsmap=NAMES)
    new.text = of.QName(root).localname
    root.insert(root.index(before[0]) if before else 0, new)
    return of.tostring(root, xml_declaration=True, encoding="UTF-8")


for _ in range(int(count) // 10):
    plan = planned()
    here, there = (of.tostring(invoice(of, plan), xml_declaration=True, encoding="UTF-8") for of in (small, etree))
    same = here == there
    if same:
        try:
            same = changed(small, here) == changed(etree, there)
        except Refused:
            counted["XML refused"] += 1
            continue
    counted["XML the same" if same else "different"] += 1
    if not same:
        print(repr(there), repr(here), file=sys.stderr)
print(dict(counted), file=sys.stderr)
sys.exit(bool(counted["different"]))
