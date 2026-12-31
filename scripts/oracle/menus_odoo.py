# Makes users who see different lists of moves, and says what Odoo's client shows each of
# them: the lists in the menu, and of each its columns and its first lines. Run through
# `odoo-bin shell` on a copy of a database, by menus_parity.sh. What the client does with
# the menu and an action is done here once more: it takes the menus that are visible, the
# view for the context of the action, and the domain with the filters that it sets. Then
# somebody chooses other filters, one and two at a time, and looks for texts.
import ast
import json

from lxml import etree
from odoo import Command
from odoo.fields import Domain
from odoo.tools import format_date

LINES = 30
MOVE = "account.move"


def shown(record, name):
    field, value = record._fields[name], record[name]
    if field.type == "many2one":
        return value.display_name or ""
    if field.type == "date":
        return format_date(record.env, value) if value else ""
    if field.type == "monetary":
        return record[field.get_currency_field(record)].format(value)
    if field.type == "selection":
        return dict(field._description_selection(record.env)).get(value, "")
    return value or ""


def of(user, company):
    env = user.env(user=user, context={"lang": user.lang, "tz": user.tz, "allowed_company_ids": [company]})
    visible, lists = env["ir.ui.menu"]._visible_menu_ids(), []

    def walk(menu):
        action = menu.sudo().action
        if action and action._name == "ir.actions.act_window" and action.res_model == MOVE and "list" in action.view_mode:
            context = ast.literal_eval(action.context or "{}")
            moves = env[MOVE].with_context(**context)
            view = next((line.view_id.id for line in action.view_ids if line.view_mode == "list"), action.view_id.id)
            views = moves.get_views([(view, "list"), (action.search_view_id.id, "search")])
            names = views["models"][MOVE]["fields"]
            columns = [node for node in etree.fromstring(views["views"]["list"]["arch"]).iterfind("field")
                       if node.get("optional") != "hide" and not eval(node.get("column_invisible") or "False", {"context": context})]
            arch, filters, groups = etree.fromstring(views["views"]["search"]["arch"]), {}, [[]]
            for node in arch:
                if node.tag == "separator":
                    groups.append([])
                elif node.tag == "filter" and not node.get("date") and not eval(node.get("invisible") or "False", {"context": context}):
                    groups[-1].append(node.get("name"))
                    filters[node.get("name")] = [node.get("string") or node.get("help"), eval(node.get("domain"), {"uid": user.id})]

            def domain(chosen, text=""):
                parts = [Domain(ast.literal_eval(action.domain or "[]"))]
                parts += [Domain.OR([filters[name][1] for name in group if name in chosen]) for group in groups if set(group) & set(chosen)]
                if text:
                    parts.append(Domain(eval(arch.find("field[@filter_domain]").get("filter_domain"), {"self": text})))
                return Domain.AND(parts)

            begins = [name for name in filters if context.get(f"search_default_{name}")]
            found = moves.search(domain(begins), limit=2 * LINES)
            names_of = list(filters)
            narrowed = [([], ""), *(([name], "") for name in names_of), *(([names_of[at - 1], name], "") for at, name in enumerate(names_of)), ([names_of[0], names_of[-1]], "")]
            some = found[:1]
            texts = {str(some.partner_id.name or "")[:4], str(some.name or "")[-5:], str(some.ref or "none"), "%", "a_b", "O'x \\ \"&=#", "zz zz"} - {""}
            narrowed += [(begins, text) for text in sorted(texts)] + [([], sorted(texts)[-1])]
            lists.append({
                "name": menu.get_external_id()[menu.id], "caption": menu.name, "section": menu.parent_id.name,
                "columns": [node.get("string") or names[node.get("name")]["string"] for node in columns],
                "search": arch.find("field[@filter_domain]").get("string"),
                "filters": [[name, filters[name][0], name in begins] for name in filters],
                "narrowed": [[chosen, text, moves.search(domain(chosen, text), limit=LINES).ids] for chosen, text in narrowed],
                "lines": [[move.id, *(shown(move, node.get("name")) for node in columns)] for move in found],
            })
        for child in env["ir.ui.menu"].search([("parent_id", "=", menu.id)]):
            if child.id in visible:
                walk(child)

    walk(env.ref("account.menu_finance"))
    return lists


company = env[MOVE].search([], limit=1).company_id
languages = [code for code, _ in env["res.lang"].get_installed()]
# What Odoo's source says in them, which a language that was only switched on has not got.
env["ir.module.module"].search([("state", "=", "installed")])._update_translations(languages, True)
users = []
for number, groups in enumerate([["group_account_invoice"], ["group_account_manager"], ["group_account_readonly"], ["group_account_user"], ["group_account_readonly", "base.group_multi_company"]]):
    groups = [env.ref(group if "." in group else f"account.{group}").id for group in ["base.group_user", *groups]]
    users.append(env["res.users"].create({
        "name": f"menus {number}", "login": f"menus_{number}", "company_id": company.id, "company_ids": [Command.set(company.ids)],
        "group_ids": [Command.set(groups)], "lang": languages[number % len(languages)],
    }))
env.cr.commit()
for user in users:
    env.invalidate_all()
    print("MENUS", json.dumps({"user": user.id, "company": company.id, "language": user.lang, "lists": of(user, company.id)}, ensure_ascii=False))
