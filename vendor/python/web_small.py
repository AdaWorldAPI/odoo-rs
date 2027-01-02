"""What Odoo uses of `requests.get`: the answer of a server as JSON. Which servers are asked
at all says `odoo_rs.fetched`, which is od-invoice's. It is compiled like Odoo's own code.
"""
import json

from odoo_rs import fetched, refused


class Response:
    def __init__(self, status_code, text, is_json):
        self.status_code = status_code
        self.ok = status_code < 400
        self.text = text
        self.is_json = is_json

    def json(self):
        if not self.is_json:
            raise ValueError("Expecting value: line 1 column 1 (char 0)")
        return json.loads(self.text)

    def __getattr__(self, name):
        return refused('%s of the answer of a server' % name)


def get(url, timeout=None):
    status_code, text, is_json = fetched(url)
    return Response(status_code, text, is_json)
