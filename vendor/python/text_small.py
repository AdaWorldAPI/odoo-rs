"""What Odoo uses of Python's `textwrap`, which is `shorten`, as `TextWrapper` does it
with `max_lines=1`, of `os.path`, which is `splitext`, and of the zones of `pytz`. It is compiled like Odoo's own
code. `scripts/oracle/shorten.py` compares both with Python's.
"""
import re

from odoo_rs import refused

PLACEHOLDER = ' [...]'
# `TextWrapper.wordsep_re`, where a space is the only blank.
CHUNK = re.compile(r"""( +|(?<=[\w!"'&.,?])-{2,}(?=\w)|[^ ]+?(?:-(?:(?<=[^\d\W]{2}-)|(?<=[^\d\W]-[^\d\W]-))(?=[^\d\W]-?[^\d\W])|(?= |$)|(?<=[\w!"'&.,?])(?=-{2,}\w)))""")


def shorten(text, width):
    chunks = [chunk for chunk in CHUNK.split(' '.join(text.split())) if chunk]
    line, length = [], 0
    while chunks and length + len(chunks[0]) <= width:
        length += len(chunks[0])
        line.append(chunks.pop(0))
    if chunks and len(chunks[0]) > width:
        # A word that is longer than the whole is broken, after a hyphen if it has one.
        word, end = chunks[0], width - length
        for at in range(width - length - 1, 0, -1):
            if word[at] == '-' and word[:at].strip('-'):
                end = at + 1
                break
        line.append(word[:end])
        length += end
        chunks[0] = word[end:]
    if line and not line[-1].strip():
        length -= len(line.pop())
    if not chunks or len(chunks) == 1 and not chunks[0].strip():
        return ''.join(line)
    while line:
        if line[-1].strip() and length + len(PLACEHOLDER) <= width:
            return ''.join(line) + PLACEHOLDER
        length -= len(line.pop())
    return PLACEHOLDER.lstrip()


def splitext(path):
    """The last dot begins the ending, unless nothing but dots is before it."""
    name = path.rfind('/') + 1
    dot = path.rfind('.')
    if dot < name or not path[name:dot].strip('.'):
        return path, ''
    return path[:dot], path[dot:]


class Zones:
    """Odoo looks in them when it groups by a time or an activity, which nothing here does."""

    def __contains__(self, zone):
        return refused('the time zone %s' % zone)


all_timezones_set = Zones()


def utcnow():
    return refused('the time of an activity')
