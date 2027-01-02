# util.py - common utility functions
# coding: utf-8
#
# Copyright (C) 2012-2021 Arthur de Jong
#
# This library is free software; you can redistribute it and/or
# modify it under the terms of the GNU Lesser General Public
# License as published by the Free Software Foundation; either
# version 2.1 of the License, or (at your option) any later version.
#
# This library is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
# Lesser General Public License for more details.
#
# You should have received a copy of the GNU Lesser General Public
# License along with this library; if not, write to the Free Software
# Foundation, Inc., 51 Franklin Street, Fifth Floor, Boston, MA
# 02110-1301 USA

"""Common utility functions for other stdnum modules, those of them that are used."""
import re

from stdnum.exceptions import InvalidFormat

_digits_re = re.compile('^[0-9]+$')

_char_map = {
    '-': '-',
    '֊': '-',
    '־': '-',
    '‐': '-',
    '‑': '-',
    '‒': '-',
    '–': '-',
    '—': '-',
    '―': '-',
    '﹣': '-',
    '－': '-',
    '᠊': '-',
    '‾': '-',
    '⁃': '-',
    '¯': '-',
    '˗': '-',
    '￣': '-',
    '\u1680': '-',
    '⁻': '-',
    '₋': '-',
    '−': '-',
    '⎯': '-',
    '⎺': '-',
    '⎻': '-',
    '⎼': '-',
    '⎽': '-',
    '⏤': '-',
    '*': '*',
    '٭': '*',
    '܍': '*',
    '⁕': '*',
    '꘎': '*',
    '﹡': '*',
    '＊': '*',
    '∗': '*',
    '⋆': '*',
    '✱': '*',
    '⁎': '*',
    '✲': '*',
    '✳': '*',
    '✺': '*',
    '✻': '*',
    '✼': '*',
    '✽': '*',
    '❊': '*',
    '❋': '*',
    ',': ',',
    '،': ',',
    '‚': ',',
    '、': ',',
    '٫': ',',
    '٬': ',',
    '′': ',',
    '⸴': ',',
    '︐': ',',
    '﹐': ',',
    '﹑': ',',
    '，': ',',
    '¸': ',',
    '.': '.',
    '·': '.',
    '·': '.',
    '۔': '.',
    '。': '.',
    '܁': '.',
    '܂': '.',
    '࠰': '.',
    '་': '.',
    '༌': '.',
    '᛫': '.',
    '•': '.',
    '․': '.',
    '‧': '.',
    '⸱': '.',
    '⸳': '.',
    '・': '.',
    '﹒': '.',
    '．': '.',
    '･': '.',
    '𐄁': '.',
    '𐤟': '.',
    '𐩐': '.',
    '˙': '.',
    '﮲': '.',
    '﮳': '.',
    '∙': '.',
    '⋅': '.',
    '/': '/',
    '࠼': '/',
    '／': '/',
    '∕': '/',
    '⟋': '/',
    '⧸': '/',
    '⁄': '/',
    ':': ':',
    '፡': ':',
    '᛬': ':',
    '᠄': ':',
    '︓': ':',
    '：': ':',
    '︰': ':',
    '﹕': ':',
    ' ': ' ',
    '\xa0': ' ',
    '\u2000': ' ',
    '\u2001': ' ',
    '\u2002': ' ',
    '\u2003': ' ',
    '\u2004': ' ',
    '\u2005': ' ',
    '\u2006': ' ',
    '\u2007': ' ',
    '\u2008': ' ',
    '\u2009': ' ',
    '\u200a': ' ',
    '\u202f': ' ',
    '\u205f': ' ',
    '\u3000': ' ',
    '０': '0',
    '𝟎': '0',
    '𝟘': '0',
    '𝟢': '0',
    '𝟬': '0',
    '𝟶': '0',
    '１': '1',
    '𝟏': '1',
    '𝟙': '1',
    '𝟣': '1',
    '𝟭': '1',
    '𝟷': '1',
    '２': '2',
    '𝟐': '2',
    '𝟚': '2',
    '𝟤': '2',
    '𝟮': '2',
    '𝟸': '2',
    '３': '3',
    '𝟑': '3',
    '𝟛': '3',
    '𝟥': '3',
    '𝟯': '3',
    '𝟹': '3',
    '４': '4',
    '𝟒': '4',
    '𝟜': '4',
    '𝟦': '4',
    '𝟰': '4',
    '𝟺': '4',
    '５': '5',
    '𝟓': '5',
    '𝟝': '5',
    '𝟧': '5',
    '𝟱': '5',
    '𝟻': '5',
    '６': '6',
    '𝟔': '6',
    '𝟞': '6',
    '𝟨': '6',
    '𝟲': '6',
    '𝟼': '6',
    '７': '7',
    '𝟕': '7',
    '𝟟': '7',
    '𝟩': '7',
    '𝟳': '7',
    '𝟽': '7',
    '８': '8',
    '𝟖': '8',
    '𝟠': '8',
    '𝟪': '8',
    '𝟴': '8',
    '𝟾': '8',
    '９': '9',
    '𝟗': '9',
    '𝟡': '9',
    '𝟫': '9',
    '𝟵': '9',
    '𝟿': '9',
    "'": "'",
    '`': "'",
    '´': "'",
    'ʾ': "'",
    'ʿ': "'",
    'ʹ': "'",
    'ʻ': "'",
    'ʼ': "'",
    'ˈ': "'",
    '̀': "'",
    '́': "'",
    '̒': "'",
    '̓': "'",
    '՚': "'",
    '‛': "'",
    '‘': "'",
    '’': "'",
}


def _clean_chars(number):
    """Replace various Unicode characters with their ASCII counterpart."""
    return ''.join(_char_map.get(x, x) for x in number)


def clean(number, deletechars=''):
    """Remove the specified characters from the supplied number."""
    try:
        number = ''.join(x for x in number)
    except Exception:
        raise InvalidFormat()
    return ''.join(x for x in _clean_chars(number) if x not in deletechars)


def isdigits(number):
    """Check whether the provided string only consists of digits."""
    # This function is meant to replace str.isdigit() which will also return
    # True for all kind of unicode digits which is generally not what we want
    return bool(_digits_re.match(number))


def to_unicode(text):
    """Convert the specified text to a unicode string, which each is."""
    return text
