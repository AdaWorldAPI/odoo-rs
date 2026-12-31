# Writes the lists of moves that Odoo's menu has: in the order of the menu what each is
# called and stands under, who sees it, which moves it finds and which columns it shows.
#
# Run through `odoo-bin shell` on a database with nothing but `account` and what it
# installs. BUTTONS_OUT is the directory. All languages are loaded for that, which nothing
# here commits. What a list finds is the domain of its action with the filters that are
# set when somebody opens it, and its columns are those that nobody has to ask for. The
# buttons in its lines are left out, and how the client writes a value.
import ast
import collections
import json
import os

from lxml import etree

MODEL = "account.move"
languages = env["res.lang"].with_context(active_test=False).search([])
languages.active = True
languages = sorted(languages.mapped("code"))
env["ir.module.module"].search([("state", "=", "installed")])._update_translations(languages, True)
env.flush_all()
env.invalidate_all()
xml_id = lambda record: record.get_external_id()[record.id]


def literal(text):
    return ast.literal_eval(text) if text else None


def found(action, context):
    """ The domain of the action, and what each group of filters adds to it. """
    parts = list(literal(action.domain) or [])
    search = env[MODEL].get_view(action.search_view_id.id, "search")["arch"]
    groups = [[]]
    for node in etree.fromstring(search):
        if node.tag == "separator":
            groups.append([])
        elif node.tag == "filter" and context.get(f"search_default_{node.get('name')}"):
            assert node.get("domain") and not node.get("date"), node.get("name")
            groups[-1].append(literal(node.get("domain")))
    known = {node.get("name") for node in etree.fromstring(search).iter("filter")}
    asked = {name.removeprefix("search_default_") for name in context if name.startswith("search_default_")}
    assert asked <= known, asked - known
    for group in groups:
        assert all(len(domain) == 1 for domain in group), group
        parts += ["|"] * (len(group) - 1) + [term for domain in group for term in domain]
    return parts


def columns(action, context, language):
    view = next((view.view_id for view in action.view_ids if view.view_mode == "list"), action.view_id)
    model = env[MODEL].with_context(**context, lang=language)
    names = model.fields_get(attributes=["string"])
    shown = []
    # Not `get_view`, which leaves out what this user may not see.
    for node in view.with_context(lang=language)._get_combined_arch().iterfind("field"):
        hidden = node.get("column_invisible") or "False"
        if node.get("optional") == "hide" or eval(hidden, {"context": context}):
            continue
        shown.append([node.get("name"), node.get("string") or names[node.get("name")]["string"], node.get("groups")])
    return shown


menus = []


def walk(menu, groups):
    groups = [*groups, sorted(xml_id(group) for group in menu.group_ids)] if menu.group_ids else groups
    action = menu.action
    if action and action._name == "ir.actions.act_window" and action.res_model == MODEL and "list" in action.view_mode:
        menus.append((menu, action, groups))
    for child in env["ir.ui.menu"].search([("parent_id", "=", menu.id)]):
        walk(child, groups)


walk(env.ref("account.menu_finance"), [])
said = collections.defaultdict(list)
for language in languages:
    rows = []
    for menu, action, groups in menus:
        context = literal(action.context) or {}
        here = menu.with_context(lang=language)
        rows.append([xml_id(menu), here.name, here.parent_id.name, groups, found(action, context), columns(action, context, language)])
    said[json.dumps(rows, ensure_ascii=False)].append(language)
with open(f"{os.environ['BUTTONS_OUT']}/account_move_menus.tsv", "w") as f:
    f.write("# The lists of account.move in the menu: its name, its caption, what it stands under, the groups that see it, what it finds and its columns. By scripts/oracle/export_menus.py.\n")
    f.write("languages\tmenus\n")
    for rows, of in sorted(said.items(), key=lambda pair: pair[1]):
        f.write(f"{','.join(of)}\t{rows}\n")
