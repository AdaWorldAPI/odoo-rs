"""Compares vendor/python/text_small.py with Python's textwrap.shorten and
os.path.splitext, on texts put together by chance. Exits 1 on a difference.

usage: shorten.py [how many] [seed]
"""
import importlib.util
import os
import pathlib
import random
import sys
import textwrap

count, seed = (sys.argv[1:] + ["20000", "1"][len(sys.argv) - 1:])[:2]
where = pathlib.Path(__file__).parents[2] / "vendor/python/text_small.py"
spec = importlib.util.spec_from_file_location("text_small", where)
small = importlib.util.module_from_spec(spec)
spec.loader.exec_module(small)

draw = random.Random(int(seed))
PIECES = ["a", "bc", "Ä", "9", "-", "--", " ", " ", "\n", "\xa0", ".", "?", "'", "64.79", "invoice", "€", "-\ufeff", "_", "x" * 30, "a-b"]
different = shortened = 0
for _ in range(int(count)):
    text = "".join(draw.choice(PIECES) for _ in range(draw.randint(0, 60)))
    width = draw.choice([12, 20, 50, 190])
    there = textwrap.shorten(text, width)
    shortened += there.endswith("[...]")
    if small.shorten(text, width) != there:
        different += 1
        print(repr(text), width, repr(there), repr(small.shorten(text, width)), file=sys.stderr)
for _ in range(int(count)):
    path = "".join(draw.choice(["a", "b", ".", ".", "/", "é", " "]) for _ in range(draw.randint(0, 9)))
    if small.splitext(path) != os.path.splitext(path):
        different += 1
        print(repr(path), os.path.splitext(path), small.splitext(path), file=sys.stderr)
print(f"{count} texts, {shortened} shortened, {different} different")
sys.exit(bool(different))
