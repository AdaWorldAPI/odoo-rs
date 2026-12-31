"""Compare the PDFs of `od-edit --print` with the HTML they are of, for
document_parity.sh: each letter that Odoo prints has to be there as often as in
the HTML, and on a document of one page no other. What is not compared is where
it is. Exits 1 on a difference, or when nothing was printed.

usage: document_print.py <documents> <directory of the PDFs> <refused> [<directory to keep some in>]
"""
import collections
import json
import pathlib
import re
import shutil
import subprocess
import sys
import unicodedata

import lxml.html

# What Odoo's own styles hide in print, in the letter of DIN 5008.
IN_THE_LETTER = "//*[contains(@class, 'invoice_note')]//*[@id='informations'] | //*[contains(@class, 'invoice_note')]/*[contains(@class, 'pt-5')]"
HIDDEN = "//script | //style | //head | //template | //*[contains(concat(' ', @class, ' '), ' d-none ')][not(contains(@class, 'd-md-table-cell'))] | //*[contains(@class, 'd-md-none')]"


def letters(text):
    """How often each letter is there, whatever stands between them. A script
    whose letters change their shape is written with other ones in a PDF."""
    text = unicodedata.normalize("NFKC", text)
    unseen = ("Cc", "Cf", "Zs", "Zl", "Zp")
    return collections.Counter(c for c in text if unicodedata.category(c) not in unseen)


def of_html(html, pages):
    root = lxml.html.document_fromstring(html)
    for hidden in root.xpath(f"{HIDDEN} | {IN_THE_LETTER}"):
        if hidden.getparent() is not None:
            hidden.drop_tree()
    for name, number in (("page", "1"), ("topage", str(pages))):
        for span in root.xpath(f"//span[@class='{name}']"):
            span.text = number
    return letters(root.text_content())


documents, pdfs, refused, keep = [*sys.argv[1:], ""][:4]
why = dict(line.rstrip("\n").split("\t", 1) for line in open(refused))
counts, reasons, shown = collections.Counter(), collections.Counter(why.values()), 0
for number, line in enumerate(open(documents)):
    if str(number) in why:
        counts["refused"] += 1
        continue
    path = pathlib.Path(pdfs, f"{number}.pdf")
    text = subprocess.run(["pdftotext", "-raw", path, "-"], capture_output=True, check=True, text=True).stdout
    pages = text.count("\f")
    there, expected = letters(text), of_html(json.loads(line)["html"], pages)
    missing, more = expected - there, there - expected
    if missing or more and pages == 1:
        counts["different"] += 1
        if (shown := shown + 1) <= 5:
            print(f"PDF {number} of {pages} pages: missing {dict(missing)}, more {dict(more)}")
            if keep:
                shutil.copy(path, keep)
                pathlib.Path(keep, f"{number}.html").write_text(json.loads(line)["html"])
        continue
    counts["the same" if pages == 1 else "the same, on several pages"] += 1
for reason, count in reasons.most_common():
    print(f"NOT PRINTED {count}: {reason}")
print(f"{sum(counts.values())} PDFs:", ", ".join(f"{n} {what}" for what, n in counts.most_common()))
sys.exit(bool(counts["different"]) or not sum(n for what, n in counts.items() if what != "refused"))
