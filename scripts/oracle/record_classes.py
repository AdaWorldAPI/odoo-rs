"""What Odoo's own classes give for crates/od-generated/tests/class_cases.py.

usage: PYTHONPATH=<checkout of odoo> python ../../../scripts/oracle/record_classes.py > class_cases.expected.tsv
(in crates/od-generated/tests)
"""
import pathlib
import sys
import warnings

sys.path.insert(0, str(pathlib.Path(__file__).parents[2] / "crates/od-generated/tests"))
warnings.simplefilter("ignore")
import odoo.fields  # noqa: E402, F401  (Odoo's modules load only in this order)
import class_cases  # noqa: E402

for name in sorted(n for n in dir(class_cases) if n.startswith("case_")):
    print(name, repr(getattr(class_cases, name)()), sep="\t")
