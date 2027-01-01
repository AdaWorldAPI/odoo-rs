# Writes what Odoo's client offers in a filter by a period (`<filter date="...">`): which
# months, quarters and years in each month of the year, what they stand for, and how they
# are called in every language.
#
# Run through `odoo-bin shell` in the checkout, on any database. BUTTONS_OUT is the
# directory, ORACLE the one of this script. All languages are loaded for that, which
# nothing here commits.
import collections
import json
import os
import subprocess

from odoo.tools.translate import code_translations

languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True


def session(language):
    """ As `/web/webclient/translations` answers. """
    parameters = language.read(["name", "code", "direction", "date_format", "time_format", "grouping", "decimal_point", "thousands_sep", "week_start"])[0]
    parameters["week_start"] = int(parameters["week_start"])
    modules = {"web": {"messages": [dict(message) for message in code_translations.get_web_translations("web", language.code)["messages"]]}}
    return {"user": {"lang": language.code, "tz": "UTC", "uid": 1}, "translations": {"hash": "x", "lang_parameters": parameters, "modules": modules, "multi_lang": True}, "given": None}


languages = languages.sorted("code")
oracle = os.environ["ORACLE"]
# Odoo limits its own memory, which a browser would not get by with.
client = subprocess.run(["sh", "-c", 'ulimit -Sv unlimited && exec node "$@"', "node", f"{oracle}/client.cjs", os.getcwd(), f"{oracle}/export_periods.mjs"], input=json.dumps([session(language) for language in languages]), capture_output=True, text=True, check=False)
assert client.returncode == 0, client.stderr
results = json.loads(client.stdout)
said = collections.defaultdict(list)
for language, of in zip(languages, results):
    assert of["months"] == results[0]["months"], language.code
    said[json.dumps([of["digits"], of["names"]], ensure_ascii=False)].append(language.code)
with open(f"{os.environ['BUTTONS_OUT']}/periods.tsv", "w") as f:
    f.write("# The periods of a filter. First for each month in which somebody asks: the name of each, whether it is a month, a quarter or a year, its group, and then which year from now, or the first and the last month and the year that it is taken with. Then by language: the digits from 1 to 0, and what each is called alone and with a year. By scripts/oracle/export_periods.py.\n")
    f.write("languages\tperiods\n")
    f.write(f"*\t{json.dumps(results[0]['months'])}\n")
    for names, of in sorted(said.items(), key=lambda pair: pair[1]):
        f.write(f"{','.join(of)}\t{names}\n")
