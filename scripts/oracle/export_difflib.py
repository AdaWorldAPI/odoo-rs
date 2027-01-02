"""Takes what `difflib.get_close_matches` is made of from Python's difflib.py into
vendor/python/close.py, to be compiled like Odoo's own code, which finds with it the term
that a translation was of. Its licence is that of Python, the PSF licence.

usage: python scripts/oracle/export_difflib.py     with the Python that runs Odoo
"""
import difflib
import inspect
import pathlib
import textwrap

METHODS = ("__init__", "set_seqs", "set_seq1", "set_seq2", "_SequenceMatcher__chain_b", "find_longest_match", "get_matching_blocks", "ratio", "quick_ratio", "real_quick_ratio")
# A named tuple is a tuple here, and the largest are the first of what is sorted.
INSTEAD = (
    ("list(map(Match._make, non_adjacent))", "non_adjacent"),
    ("_nlargest(n, result)", "sorted(result, reverse=True)[:n]"),
)


def source(of):
    """ The source without what it says of itself, in which there are examples. """
    text = textwrap.dedent(inspect.getsource(of))
    if of.__doc__ and text.count('"""') >= 2:
        start, _, rest = text.partition('"""')
        text = start.rstrip() + rest.partition('"""')[2]
    return text


methods = "\n".join(textwrap.indent(source(vars(difflib.SequenceMatcher)[name]), "    ") for name in METHODS)
text = f'''# Copyright (C) 2001-2024 Python Software Foundation

"""How Python finds the texts that are most like another: `get_close_matches` of its
difflib.py and what it needs. Licensed to PSF under a Contributor Agreement. By
scripts/oracle/export_difflib.py.
"""


def Match(a, b, size):
    return (a, b, size)


{source(difflib._calculate_ratio)}

class SequenceMatcher:
{methods}

{source(difflib.get_close_matches)}'''
for old, new in INSTEAD:
    assert text.count(old) == 1, old
    text = text.replace(old, new)
(pathlib.Path(__file__).resolve().parents[2] / "vendor/python/close.py").write_text(text)
