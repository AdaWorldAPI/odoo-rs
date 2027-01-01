"""Whether a number is an IBAN, as `validate_iban` of Odoo's `base_iban` says it. That
one makes a number of all digits of it, which has more than the runtime has here: this
takes the remainder digit by digit. What is wrong with one that is none is not said, for
nobody writes a bank account here. It is compiled like Odoo's own code, and
`scripts/oracle/iban_small.py` compares it with Odoo's.
"""
import re

from odoo.addons.base_iban.models.res_partner_bank import _map_iban_template, normalize_iban
from odoo.exceptions import ValidationError

DIGITS = '0123456789abcdefghijklmnopqrstuvwxyz'


def validate_iban(iban):
    iban = normalize_iban(iban)
    template = _map_iban_template.get(iban[:2].lower())
    if not template or len(iban) != len(template.replace(' ', '')) or not re.fullmatch('[a-zA-Z0-9]+', iban):
        raise ValidationError('no IBAN')
    left = 0
    for char in iban[4:] + iban[:4]:
        digit = DIGITS.find(char.lower())
        left = (left * (10 if digit < 10 else 100) + digit) % 97
    if left != 1:
        raise ValidationError('no IBAN')
