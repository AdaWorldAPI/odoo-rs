"""What Odoo asks of `phonenumbers`, the library of Google's that knows the telephone numbers
of all countries. The host has the same in Rust: it answers for a number everything at once.
It is compiled like Odoo's own code, which decides what becomes of the number.
"""
from phonenumbers.phonenumberutil import NumberParseException

from odoo_rs import phone_number


class PhoneNumber:
    def __init__(self, country_code, formats, reason, is_valid):
        self.country_code = country_code
        self.formats = formats
        self.reason = reason
        self.is_valid = is_valid


def parse(number, region=None, keep_raw_input=False):
    known = phone_number(number, region)
    if isinstance(known, str):
        raise NumberParseException(known)
    return PhoneNumber(*known)


def format_number(number, how):
    return number.formats[how]


def is_possible_number(number):
    return number.reason == 0


def is_possible_number_with_reason(number):
    return number.reason


def is_valid_number(number):
    return number.is_valid


# By their names in `phonenumbers`.
E164 = 0
INTERNATIONAL = 1
NATIONAL = 2
RFC3966 = 3
INVALID_COUNTRY_CODE = 1
TOO_SHORT = 2
TOO_LONG = 3
