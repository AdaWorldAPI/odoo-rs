"""What `odoo.tools.translate` uses of lxml for the terms of a text in HTML, as far as
lxml_small.py reads HTML. It is compiled like Odoo's own code.
"""
import re

from lxml import etree
from odoo.tools.translate import html_translate
from odoo_rs import refused

# As Odoo's, which is for many lines too: nothing in it is about where one ends.
avoid_pattern = re.compile(r"\s*<!DOCTYPE", re.IGNORECASE)


def _known(element):
    """Each child knows its parent, out of which it is taken when it goes elsewhere."""
    for child in element:
        child.parent = element
        _known(child)


def parse_html(text):
    """`html.fragment_fromstring(text)` of one element with everything in it."""
    body = etree.fromstring(text, etree.HTMLParser())[0]
    if body.text or len(body) != 1 or body[0].tail:
        refused('HTML of more than one element')
    element = body[0]
    _known(element)
    return element


class html_terms:
    """`html_translate` with the functions that it has as attributes."""

    def __call__(self, callback, value):
        return html_translate(callback, value)

    def get_text_content(self, term):
        content = ''.join(self.texts(parse_html('<div>%s</div>' % term)))
        return ' '.join(content.split())

    def texts(self, element):
        out = [element.text or '']
        for child in element:
            out += self.texts(child)
            out.append(child.tail or '')
        return out

    def is_text(self, term):
        return not len(parse_html('<div>%s</div>' % term))
