"""What `url_parse` of Odoo's copy of Werkzeug gives for a text: there it is a named tuple
with its ends in many methods, of which Odoo uses these. It is compiled like Odoo's own code,
which reads and writes the address. `scripts/oracle/text_answers.py` has Odoo's answers.
"""
from odoo._monkeypatches.werkzeug import url_unparse

from odoo_rs import refused


class URL:
    def __init__(self, scheme, netloc, path, query, fragment):
        self.scheme = scheme
        self.netloc = netloc
        self.path = path
        self.query = query
        self.fragment = fragment

    def replace(self, **kwargs):
        parts = {'scheme': self.scheme, 'netloc': self.netloc, 'path': self.path, 'query': self.query, 'fragment': self.fragment, **kwargs}
        return URL(**parts)

    def to_url(self):
        return url_unparse((self.scheme, self.netloc, self.path, self.query, self.fragment))


def methodcaller(name, encoding):
    """It would make an address of bytes, of which there is none."""
    return refused('an address of bytes')
