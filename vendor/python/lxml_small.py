"""What Odoo uses of `lxml.etree`, as far as it is known here: tidy HTML is read,
and elements that are made and filled are written, as XML or as HTML. XML is read as
it is written here.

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
WHOLE = re.compile('<body>(.*)</body>', re.S)
XML_NAME = '[A-Za-z_][A-Za-z0-9_.-]*(?::[A-Za-z_][A-Za-z0-9_.-]*)?'
XML_PIECE = re.compile(r"""<(/?)(%s)((?:[ \n]+%s="[^"<>]*")*)(/?)>|([^<>]+)|(.)""" % (XML_NAME, XML_NAME), re.S)
XML_ATTRIBUTE = re.compile('(%s)="([^"]*)"' % XML_NAME)
XML_NAMED = {'&amp;': '&', '&lt;': '<', '&gt;': '>', '&quot;': '"', '&#13;': '\r', '&#10;': '\n', '&#9;': '\t'}
OF_NAMES = re.compile(r"//\*\[(local-name\(\)='[A-Za-z]+'(?: or local-name\(\)='[A-Za-z]+')*)\]")
ATTRIBUTE = re.compile(r"""([a-z-]+)=(?:"([^"]*)"|'([^']*)'|([^ \n"']+))""")


# `odoo.tools.misc.SKIPPED_ELEMENT_TYPES`: comments and the like are not read here.
SKIPPED_ELEMENT_TYPES = ()


class QName:
    def __init__(self, namespace, tag=None):
        if tag is None:
            # Of an element.
            self.text = namespace.tag
        else:
            self.text = '{%s}%s' % (namespace, tag)

    @property
    def localname(self):
        return self.text.split('}')[-1]


class Pictures:
    """The text of a message as Odoo looks through it for the pictures that are files of
    the message. One that has such a picture is refused, so there is none."""

    def __init__(self, text):
        if 'cid:' in text or 'data-filename' in text:
            refused('a message with a picture that is a file of it')

    def iter(self, tag):
        return []

    def xpath(self, path):
        refused('%s in a message' % path)


class Element:
    def __init__(self, tag, nsmap=None):
        self.tag = tag
        self.nsmap = nsmap or {}
        self.attrib = {}
        self.text = None
        self.tail = None
        self.children = []
        # Only terms_small.py says it, for what it parsed.
        self.parent = None

    def getparent(self):
        return self.parent

    def _moved(self, element):
        if element.parent is not None:
            element.parent.remove(element)
        element.parent = self

    def get(self, name, default=None):
        return self.attrib.get(name, default)

    def set(self, name, value):
        self.attrib[name] = value

    def append(self, element):
        self._moved(element)
        self.children.append(element)

    def insert(self, at, element):
        self._moved(element)
        self.children.insert(at, element)

    def index(self, element):
        for at, child in enumerate(self.children):
            if child is element:
                return at
        raise ValueError('Element is not a child of this node.')

    def remove(self, element):
        self.children.pop(self.index(element))
        element.parent = None

    def __iter__(self):
        # What is taken out meanwhile ends nothing.
        return iter(list(self.children))

    def __len__(self):
        return len(self.children)

    def __getitem__(self, at):
        return self.children[at]

    def iter(self):
        yield self
        yield from self.below()

    def below(self):
        for child in self.children:
            yield child
            yield from child.below()

    def findall(self, path):
        if not path.startswith('.//') or not path[3:].isalnum():
            refused('the path %s' % path)
        return [element for element in self.below() if element.tag == path[3:]]

    def xpath(self, path):
        if by_name := OF_NAMES.fullmatch(path):
            names = re.findall("'([A-Za-z]+)'", by_name[1])
            return [element for element in self.iter() if element.tag.split('}')[-1] in names]
        # Only what is asked of a whole document.
        if path != '//body' or self.tag != 'html':
            refused('the path %s' % path)
        return self.findall('.//body')


class Address:
    """ The fields of an address in a form, by their names. Odoo puts them in the order of
    a country, for which it takes one out and puts it after another. """
    def __init__(self, names):
        self.names = list(names)

    def xpath(self, path):
        if path != "//div[hasclass('o_address_format')]":
            refused('the path %s' % path)
        return [self]

    def find(self, path):
        name = path.removeprefix(".//field[@name='").removesuffix("']")
        if path != ".//field[@name='%s']" % name:
            refused('the path %s' % path)
        return Line(self, name) if name in self.names else None


class Line:
    def __init__(self, address, name):
        self.address = address
        self.name = name

    def addnext(self, line):
        # After itself it stays where it is.
        if line.name == self.name:
            return
        names = self.address.names
        names.remove(line.name)
        names.insert(names.index(self.name) + 1, line.name)


class HTMLParser:
    def __init__(self, encoding=None):
        # Of bytes. What is read here is text.
        self.encoding = encoding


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


def _xml_said(written):
    def named(found):
        if found[0] not in XML_NAMED:
            refused('the entity %s' % found[0])
        return XML_NAMED[found[0]]

    return re.sub('&[#a-zA-Z0-9]*;?', named, written)


def _xml_name(name, nsmap, attribute=False):
    prefix, _colon, local = name.rpartition(':')
    if not prefix:
        return name if attribute or None not in nsmap else '{%s}%s' % (nsmap[None], name)
    if prefix not in nsmap:
        refused('a prefix without a namespace: %s' % prefix)
    return '{%s}%s' % (nsmap[prefix], local)


def _from_xml(text):
    """A document as `tostring` writes it: with all namespaces at its root."""
    text = text.removeprefix("<?xml version='1.0' encoding='UTF-8'?>").strip(BLANKS)
    root, opened, nsmap = None, [], {}
    for found in XML_PIECE.finditer(text):
        ends, tag, attributes, alone, words, other = found.groups()
        if other or root is not None and not opened:
            refused('XML of another kind')
        if words:
            if root is None:
                refused('XML of another kind')
            _put(opened[-1], _xml_said(words))
            continue
        if ends:
            if not opened or attributes or alone or opened[-1].tag != _xml_name(tag, nsmap):
                refused('XML of another kind')
            opened.pop()
            continue
        given = XML_ATTRIBUTE.findall(attributes)
        if root is None:
            for name, value in given:
                if name == 'xmlns' or name.startswith('xmlns:'):
                    nsmap[name[6:] or None] = _xml_said(value)
            given = [(name, value) for name, value in given if name != 'xmlns' and not name.startswith('xmlns:')]
        elif any(name == 'xmlns' or name.startswith('xmlns:') for name, value in given):
            refused('an element with namespaces of its own')
        element = Element(_xml_name(tag, nsmap), nsmap)
        for name, value in given:
            element.set(_xml_name(name, nsmap, attribute=True), _xml_said(value))
        if root is None:
            root = element
        else:
            opened[-1].append(element)
        if not alone:
            opened.append(element)
    if root is None or opened:
        refused('XML of another kind')
    return root


def fromstring(text, parser=None):
    if parser is None:
        return _from_xml(text.decode() if isinstance(text, bytes) else text)
    if not isinstance(parser, HTMLParser):
        refused('XML is not read')
    root, body = Element('html'), Element('body')
    # A paragraph that nobody wrote, around the text that a document begins with.
    opened, implied = [root], False
    if inside := WHOLE.fullmatch(text):
        # Somebody wrote where the body begins, and in it nothing is implied.
        text = inside[1]
        root.append(body)
        opened.append(body)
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


# What an address may have as it stands, besides letters and digits.
OF_ADDRESSES = "-_.!~*'()\"#$%&+,/:;<=>?@[\\]^`{|}"
HEX = '0123456789ABCDEF'


def _address(text):
    """An address as libxml2 writes it, in which its `;` and `&` stay what they are."""
    out = []
    for char in text.lstrip(BLANKS):
        if char.isascii() and char.isalnum() or char in OF_ADDRESSES:
            out.append(char)
            continue
        for byte in char.encode():
            out.append('%' + HEX[byte // 16] + HEX[byte % 16])
    return ''.join(out)


def _write_html(element, out):
    out.append('<' + element.tag)
    for name, value in element.attrib.items():
        value = _escape(value)
        if name in ('href', 'src', 'action') or name == 'name' and element.tag == 'a':
            value = _address(value)
        if '"' not in value:
            out.append(' %s="%s"' % (name, value))
        elif "'" not in value:
            out.append(" %s='%s'" % (name, value))
        else:
            out.append(' %s="%s"' % (name, value.replace('"', '&quot;')))
    out.append('>')
    # An empty item is not ended, for it need not be.
    if element.tag not in EMPTY and (element.tag != 'li' or element.text or element.children):
        out.append(_escape(element.text or ''))
        for child in element.children:
            _write_html(child, out)
        out.append('</%s>' % element.tag)
    out.append(_escape(element.tail or ''))


def tostring(element, xml_declaration=None, encoding=None, method='xml'):
    out = []
    if method == 'html':
        if encoding != 'unicode' or xml_declaration or element.nsmap:
            refused('HTML of another kind')
        _write_html(element, out)
        return ''.join(out)
    _write(element, element.nsmap, out)
    if encoding == 'unicode' and not xml_declaration:
        return ''.join(out)
    if not xml_declaration or encoding != 'UTF-8':
        refused('XML of another kind')
    return ("<?xml version='1.0' encoding='UTF-8'?>\n" + ''.join(out)).encode()
