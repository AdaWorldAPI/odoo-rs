# Writes the lists of moves that Odoo's menu has: in the order of the menu what each is
# called and stands under, who sees it, which moves it finds, which columns it
# shows, and what it is searched by.
#
# Run through `odoo-bin shell` on a database with nothing but `account` and what it
# installs. BUTTONS_OUT is the directory. All languages are loaded for that, which nothing
# here commits. What a list finds is the domain of its action, and its columns are those that nobody has to ask for. The
# buttons in its lines are left out, and how the client writes a value.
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


# What stands for the text that somebody looks for, and for who looks.
NAMES = {"self": {"self": True}, "uid": {"uid": True}}


def literal(text):
    return eval(text, {"__builtins__": {}}, NAMES) if text else None


def nodes(arch):
    """ Those that Odoo shows without its debug mode; by its view what stands in
    `base.group_no_one` is only shown in that. """
    env["ir.ui.view"]._postprocess_debug_to_cache(arch)
    return [node for node in arch if node.get("__debug__") != "True"]


def of_addons(domain):
    """ The fields in it that another addon adds: without that there is no such filter. """
    fields = [env[MODEL]._fields[term[0].partition(".")[0]] for term in domain or [] if isinstance(term, tuple)]
    return sorted({field.name for field in fields if field._module != "account" and field.name not in env["base"]._fields})


def search(action, context, language):
    """ What the list is searched by, with its caption, and the filters: each with its
    caption, what it finds, the number of its group, whether it is set when somebody opens
    the list, who sees it, and the fields it needs of other addons. The client joins those of a group by "or" and the groups by
    "and". Filters by a period, and how lines are grouped, are not taken. """
    # Not `get_view`, which leaves out what this user may not see.
    arch = action.search_view_id.with_context(lang=language)._get_combined_arch()
    field = arch.find("field[@filter_domain]")
    assert not of_addons(literal(field.get("filter_domain")))
    number, filters = 0, []
    for node in nodes(arch):
        if node.tag == "separator":
            number += 1
        elif node.tag == "filter" and not node.get("date") and not eval(node.get("invisible") or "False", {"context": context}):
            is_set = bool(context.get(f"search_default_{node.get('name')}"))
            domain = literal(node.get("domain"))
            filters.append([node.get("name"), node.get("string") or node.get("help"), domain, number, is_set, node.get("groups") or None, of_addons(domain)])
    asked = {name.removeprefix("search_default_") for name in context if name.startswith("search_default_")}
    assert asked == {name for name, _, _, _, is_set, *_ in filters if is_set}, asked
    return [[field.get("string"), literal(field.get("filter_domain"))], filters]


def columns(action, context, language):
    view = next((view.view_id for view in action.view_ids if view.view_mode == "list"), action.view_id)
    model = env[MODEL].with_context(**context, lang=language)
    names = model.fields_get(attributes=["string"])
    shown = []
    # Not `get_view`, which leaves out what this user may not see.
    for node in nodes(view.with_context(lang=language)._get_combined_arch()):
        if node.tag != "field":
            continue
        hidden = node.get("column_invisible") or "False"
        if node.get("optional") == "hide" or eval(hidden, {"context": context}):
            continue
        shown.append([node.get("name"), node.get("string") or names[node.get("name")]["string"], node.get("groups") or None])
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
        rows.append([xml_id(menu), here.name, here.parent_id.name, groups, literal(action.domain) or [], columns(action, context, language), *search(action, context, language), context.get("default_move_type")])
    said[json.dumps(rows, ensure_ascii=False)].append(language)
with open(f"{os.environ['BUTTONS_OUT']}/account_move_menus.tsv", "w") as f:
    f.write("# The lists of account.move in the menu: its name, its caption, what it stands under, the groups that see it, what it finds, its columns, what it is searched by, its filters, and the type of a new move. By scripts/oracle/export_menus.py.\n")
    f.write("languages\tmenus\n")
    for rows, of in sorted(said.items(), key=lambda pair: pair[1]):
        f.write(f"{','.join(of)}\t{rows}\n")
