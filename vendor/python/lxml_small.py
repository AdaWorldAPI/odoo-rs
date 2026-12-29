"""What Odoo uses of `lxml.etree`, as far as it is known here: tidy HTML is read,
and elements that are made and filled are written.

It is compiled like Odoo's own code, in place of lxml, whose C library is not
here. HTML is tidy when every element in it ends where it should and none ends
another; any other is refused. `scripts/oracle/lxml_small.py` compares it with lxml.
"""
import re

from odoo_rs import refused

# What stands within a line, what may have lines in it, and what may have both.
INLINE = {'a', 'b', 'br', 'code', 'em', 'font', 'i', 'img', 's', 'small', 'span', 'strong', 'u'}
LINES = {'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'p'}
BLOCKS = {'blockquote', 'div', 'li'}
LISTS = {'ol', 'ul'}
EMPTY = {'br', 'img'}
BLANKS = ' \t\n'
NAMED = {'&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#34;': '"', '&#39;': "'", '&nbsp;': '\xa0', '&#160;': '\xa0'}
PIECE = re.compile(r"""<(/?)([a-z][a-z0-9]*)((?:[ \n]+[a-z][a-z-]*=(?:"[^"<>]*"|'[^'<>]*'|[^ \n"'<>=/&]+))*) ?(/?)>|([^<>]+)|(.)""", re.S)
ATTRIBUTE = re.compile(r"""([a-z-]+)=(?:"([^"]*)"|'([^']*)'|([^ \n"']+))""")


class QName:
    def __init__(self, namespace, tag):
        self.text = '{%s}%s' % (namespace, tag)


class Element:
    def __init__(self, tag, nsmap=None):
        self.tag = tag
        self.nsmap = nsmap or {}
        self.attrib = {}
        self.text = None
        self.tail = None
        self.children = []

    def get(self, name):
        return self.attrib.get(name)

    def set(self, name, value):
        self.attrib[name] = value

    def append(self, element):
        self.children.append(element)

    def __len__(self):
        return len(self.children)

    def below(self):
        for child in self.children:
            yield child
            yield from child.below()

    def findall(self, path):
        if not path.startswith('.//') or not path[3:].isalnum():
            refused('the path %s' % path)
        return [element for element in self.below() if element.tag == path[3:]]

    def xpath(self, path):
        # Only what is asked of a whole document.
        if path != '//body' or self.tag != 'html':
            refused('the path %s' % path)
        return self.findall('.//body')


class HTMLParser:
    pass


class XMLParser:
    def __init__(self, recover=False, resolve_entities=True):
        refused('XML is not read')


def _said(written):
    """A text or the value of an attribute."""
    def named(found):
        if found[0] not in NAMED:
            refused('the entity %s' % found[0])
        return NAMED[found[0]]

    if re.search('[\x00-\x08\x0b-\x1f\x7f-\x9f]', written):
        refused('a control character')
    return re.sub('&[#a-zA-Z0-9]*;?', named, written)


def _put(element, text):
    """Add a text behind what an element has."""
    if element.children:
        last = element.children[-1]
        last.tail = (last.tail or '') + text
    else:
        element.text = (element.text or '') + text


def _fits(tag, parent, opened):
    if tag in INLINE:
        return parent not in LISTS and not (tag == 'a' and 'a' in opened)
    if tag == 'li':
        return parent in LISTS
    return parent == 'body' or parent in BLOCKS


def fromstring(text, parser=None):
    if not isinstance(parser, HTMLParser):
        refused('XML is not read')
    root, body = Element('html'), Element('body')
    # A paragraph that nobody wrote, around the text that a document begins with.
    opened, implied = [root], False
    for found in PIECE.finditer(text):
        ends, tag, attributes, alone, words, other = found.groups()
        if other:
            refused('HTML that is not tidy')
        if words:
            words = _said(words)
            if opened[-1] is root:
                if not words.strip(BLANKS):
                    continue
                root.append(body)
                implied = Element('p')
                body.append(implied)
                opened += [body, implied]
                words = words.lstrip(BLANKS)
            _put(opened[-1], words)
            continue
        if ends:
            if attributes or alone or opened[-1].tag != tag or opened[-1] is implied or len(opened) < 3:
                refused('HTML that is not tidy')
            opened.pop()
            continue
        if opened[-1] is root:
            root.append(body)
            opened.append(body)
        if opened[-1] is implied and tag not in INLINE:
            opened.pop()
        if tag not in INLINE | LINES | BLOCKS | LISTS or bool(alone) and tag not in EMPTY or not _fits(tag, opened[-1].tag, [e.tag for e in opened]):
            refused('HTML that is not tidy')
        element = Element(tag)
        for name, double, single, bare in ATTRIBUTE.findall(attributes):
            if name in element.attrib:
                refused('HTML that is not tidy')
            element.set(name, _said(double or single or bare))
        opened[-1].append(element)
        if tag not in EMPTY:
            opened.append(element)
    if len(opened) > (3 if opened[-1] is implied else 2):
        refused('HTML that is not tidy')
    return root


def _escape(text):
    return text.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;').replace('\r', '&#13;')


def _quoted(text):
    return '"%s"' % _escape(text).replace('"', '&quot;').replace('\n', '&#10;').replace('\t', '&#9;')


def _named(name, prefixes, attribute=False):
    """A name with the prefix that stands for its namespace."""
    if not name.startswith('{'):
        return name
    namespace, local = name[1:].split('}')
    for prefix, of in prefixes.items():
        if of == namespace and (prefix is not None or not attribute):
            return local if prefix is None else '%s:%s' % (prefix, local)
    refused('a namespace without a prefix: %s' % namespace)


def _write(element, prefixes, out):
    tag = _named(element.tag, prefixes)
    out.append('<' + tag)
    if element.nsmap != prefixes:
        refused('an element with namespaces of its own')
    if len(out) == 1:
        for prefix, namespace in prefixes.items():
            out.append(' xmlns%s=%s' % ('' if prefix is None else ':' + prefix, _quoted(namespace)))
    for name, value in element.attrib.items():
        out.append(' %s=%s' % (_named(name, prefixes, attribute=True), _quoted(value)))
    if element.text is None and not element.children:
        out.append('/>')
    else:
        out.append('>')
        if element.text:
            out.append(_escape(element.text))
        for child in element.children:
            _write(child, prefixes, out)
        out.append('</%s>' % tag)
    if element.tail:
        out.append(_escape(element.tail))


def tostring(element, xml_declaration=None, encoding=None):
    out = []
    _write(element, element.nsmap, out)
    if encoding == 'unicode' and not xml_declaration:
        return ''.join(out)
    if not xml_declaration or encoding != 'UTF-8':
        refused('XML of another kind')
    return ("<?xml version='1.0' encoding='UTF-8'?>\n" + ''.join(out)).encode()
