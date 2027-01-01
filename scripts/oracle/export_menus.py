# Writes the lists that Odoo's menu of the accounting has of moves, payments, contacts and products:
# in the order of the menu what each is called and stands under, who sees it, what it finds,
# which columns it shows, and what it is searched by.
#
# Run through `odoo-bin shell` on a database with `account`, `account_peppol` and what they
# install. BUTTONS_OUT is the directory. All languages are loaded for that, which nothing
# here commits. What a list finds is the domain of its action, and its columns are those that nobody has to ask for. The
# buttons in its lines are left out, and how the client writes a value.
import collections
import json
import os

from lxml import etree

MODELS = ("account.move", "account.payment", "res.partner", "product.template")
# Columns that the client makes of more than the value of their field: pictures, activities,
# and how many documents somebody has.
WIDGETS = ("image", "list_activity", "contact_statistics", "boolean_favorite", "activity_exception")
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


# The addons that are there wherever `account` is.
OWN = {"base", "account", *env.ref("base.module_account").upstream_dependencies(exclude_states=("unknown",)).mapped("name")}


def of_addons(model, domain):
    """ The fields in it that another addon adds: without that there is no such filter. """
    fields = [env[model]._fields[term[0].partition(".")[0]] for term in domain or [] if isinstance(term, tuple)]
    return sorted({field.name for field in fields if field._module not in OWN and field.name not in env["base"]._fields})


def view_of(model, kind):
    return env["ir.ui.view"].browse(env["ir.ui.view"].default_view(model._name, kind))


def search(action, context, language):
    """ What the list is searched by, with its caption, and the filters: each with its
    caption, what it finds, the number of its group, whether it is set when somebody opens
    the list, who sees it, the fields it needs of other addons, and the date of one by a
    period. The client joins those of a group by "or" and the groups by "and". How lines are
    grouped is not taken. """
    # Not `get_view`, which leaves out what this user may not see.
    model = env[action.res_model]
    view = action.search_view_id or view_of(model, "search")
    arch = view.with_context(lang=language)._get_combined_arch()
    field = arch.find("field[@filter_domain]")
    assert not of_addons(model._name, literal(field.get("filter_domain")))
    number, filters, names = 0, [], collections.Counter()
    for node in nodes(arch):
        if node.tag == "separator":
            number += 1
        elif node.tag == "filter" and "group_by" not in (node.get("context") or "") and not eval(node.get("invisible") or "False", {"context": context}):
            is_set = bool(context.get(f"search_default_{node.get('name')}"))
            domain, date = literal(node.get("domain") or "[]"), node.get("date")
            # Of such a one the periods are those of export_periods.py: it says no others,
            # nothing else is found by it, and none begins with it.
            assert not date or (model._fields[date].type == "date" and not (domain or is_set or len(node)) and not {"start_year", "end_year", "start_month", "end_month", "default_period"} & set(node.attrib)), node.attrib
            # Two can have one name.
            names[node.get("name")] += 1
            name = node.get("name") + f"-{names[node.get('name')]}" * (names[node.get("name")] > 1)
            filters.append([name, node.get("string") or node.get("help"), domain, number, is_set, node.get("groups") or None, of_addons(model._name, [(date, "=", False)] if date else domain), date])
    asked = {name.removeprefix("search_default_") for name in context if name.startswith("search_default_")}
    # One that only another addon has is set where that is there.
    assert asked - {node.get("name") for node in arch.iter("filter")} == asked - {name for name, _, _, _, is_set, *_ in filters if is_set}, asked
    caption = field.get("string") or model.with_context(lang=language).fields_get([field.get("name")], ["string"])[field.get("name")]["string"]
    return [[caption, literal(field.get("filter_domain"))], filters]


def columns(action, context, language):
    model = env[action.res_model]
    view = next((view.view_id for view in action.view_ids if view.view_mode == "list"), action.view_id) or view_of(model, "list")
    model = model.with_context(**context, lang=language)
    names = model.fields_get(attributes=["string"])
    shown = []
    # Not `get_view`, which leaves out what this user may not see.
    for node in nodes(view.with_context(lang=language)._get_combined_arch()):
        if node.tag != "field" or node.get("widget") in WIDGETS:
            continue
        hidden = node.get("column_invisible") or "False"
        if node.get("optional") == "hide" or eval(hidden, {"context": context}):
            continue
        # A number that a widget shows as an amount, and whether it keeps its own digits.
        money = []
        if node.get("widget") == "monetary" and model._fields[node.get("name")].type != "monetary":
            options = literal(node.get("options")) or {}
            money = [[options.get("currency_field", "currency_id"), bool(options.get("field_digits"))]]
        shown.append([node.get("name"), node.get("string") or names[node.get("name")]["string"], node.get("groups") or None, *money])
    return shown


menus = []


def walk(menu, groups):
    groups = [*groups, sorted(xml_id(group) for group in menu.group_ids)] if menu.group_ids else groups
    action = menu.action
    if action and action._name == "ir.actions.act_window" and action.res_model in MODELS and "list" in action.view_mode:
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
        rows.append([xml_id(menu), here.name, here.parent_id.name, groups, literal(action.domain) or [], columns(action, context, language), *search(action, context, language), context.get("default_move_type"), action.res_model, {name: value for name, value in context.items() if not name.startswith("search_default_")}])
    said[json.dumps(rows, ensure_ascii=False)].append(language)
with open(f"{os.environ['BUTTONS_OUT']}/menus.tsv", "w") as f:
    f.write("# The lists in the menu: its name, its caption, what it stands under, the groups that see it, what it finds, its columns, what it is searched by, its filters, the type of a new move, its model and its context. By scripts/oracle/export_menus.py.\n")
    f.write("languages\tmenus\n")
    for rows, of in sorted(said.items(), key=lambda pair: pair[1]):
        f.write(f"{','.join(of)}\t{rows}\n")
