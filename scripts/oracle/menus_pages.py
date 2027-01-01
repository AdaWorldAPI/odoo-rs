# Compares the pages of od-web with what menus_odoo.py said: every way that a click on the
# menu or on a line can take, the headings and every cell. Used by menus_parity.sh.
#
# usage: menus_pages.py <menus.ndjson> <pages.conf> <user> <cookie> <address>
import json
import sys
import urllib.parse
import urllib.request

from lxml import html

said, conf, user, cookie, address = sys.argv[1:]
wanted = next(of for of in map(json.loads, open(said)) if of["user"] == int(user))
shelves = dict(line.strip().removeprefix("shelf=").split("|")[::-1] for line in open(conf) if line.startswith("shelf="))
does = {tuple(line.strip().removeprefix("do=").split("|")) for line in open(conf) if line.startswith("do=")}
differences = cells = asked = of_lines = of_fields = 0


def differ(what, odoo, here):
    global differences
    if odoo != here:
        differences += 1
        print(f"user {user}, {what}:\n  Odoo {odoo}\n  here {here}")


def page(path):
    asked = urllib.request.Request(address + path, headers={"Cookie": cookie})
    try:
        with urllib.request.urlopen(asked) as answer:
            return answer.status, html.fromstring(answer.read())
    except urllib.error.HTTPError as answer:
        return answer.code, None


def text(node):
    return " ".join(node.text_content().split())


def compare_card(what, model, wanted, shown):
    """ The whole form of a payment or a contact: parts, lists and buttons. """
    global of_fields
    plain = lambda cells: [" ".join(str(cell).split()) for cell in cells]
    shown = html.fromstring("<section/>") if shown is None else shown
    parts = [[text(part.find(".//h2")), [[text(field.find("dt")), text(field.find("dd"))] for field in part.iterfind(".//dl/div")]] for part in shown.iterfind(".//section[@class='ogar-fieldview']")]
    lists = [{"caption": text(of.find("summary")), "columns": [text(cell) for cell in of.iterfind(".//thead//th")], "lines": [[text(cell) for cell in row.iterfind("td")] for row in of.iterfind(".//tbody/tr")]} for of in shown.iterfind(".//details[@class='lines']")]
    wanted_parts = [[" ".join(title.split()), [plain(field) for field in fields]] for title, fields in wanted["parts"]]
    differ(f"the parts of {what}", [title for title, _ in wanted_parts], [title for title, _ in parts])
    for (title, fields), (_, others) in zip(wanted_parts, parts):
        differ(f"{title} of {what}", fields, others)
        of_fields += len(fields)
    differ(f"the lists of {what}", [{"caption": of["caption"], "columns": of["columns"], "lines": [plain(line) for line in of["lines"]]} for of in wanted["lists"]], lists)
    differ(f"the buttons of {what}", [caption for method, caption in wanted["buttons"] if (model, method) in does], [text(button) for button in shown.iterfind(".//div[@class='deeds']//button")])


start = f"/moves/{wanted['company']}/"
for name, word in shelves.items():
    here = next((of for of in wanted["lists"] if of["name"] == name), None)
    status, first = page(start + word)
    differ(f"whether {name} is there", here is not None, status == 200)
    if here is None or status != 200:
        continue
    menu = [[text(section), text(link), link.get("href").split("?")[0]] for section in first.iterfind(".//nav[@class='nav']/h2") for link in section.getnext().iterfind(".//a")]
    differ("the menu", [[of["section"], of["caption"], start + shelves[of["name"]]] for of in wanted["lists"]], menu)
    title = first.find(".//h1")
    makes = title.find("a[@class='make']")
    of_moves = here["model"] == "account.move"
    # What is made and changed on the pages.
    fills = of_moves or here["model"] == "account.payment"
    here["makes"] &= fills
    differ(f"who makes one from {name}", here["makes"], makes is not None)
    status_of_new, _ = page(f"/forms/{wanted['company']}/{word}/new")
    differ(f"who has a new form from {name}", 200 if here["makes"] else 404, status_of_new)
    if makes is not None:
        makes.drop_tree()
    differ(f"the title of {name}", here["caption"], text(title))
    _, second = page(f"{start}{word}?page=2")
    differ(f"the way on from {name}", len(here["lines"]) > 30, bool(first.findall(".//a[@rel='next']")))
    lines = []
    for number, half in enumerate((first, second), 1):
        for row in half.iterfind(".//tbody/tr"):
            id, texts = int(row.get("id")[1:]), [text(cell) for cell in row.iterfind("td")]
            links = {link.get("href") for link in row.iterfind(".//a")}
            differ(f"the way to {id}", True, len(links) == 1 and links.pop().startswith(f"{start}{word}?page={number}&open={id}&"))
            lines.append([id, *texts])
    if lines:
        differ(f"the columns of {name}", here["columns"], [text(cell) for cell in first.iterfind(".//thead//th")])
    odoo = [[line[0], *(" ".join(cell.split()) for cell in line[1:])] for line in here["lines"]]
    # A draft without a number would have nothing to click on.
    odoo = [[line[0], line[1] or "Entwurf", *line[2:]] for line in odoo] if of_moves else odoo
    differ(f"which moves {name} has", [line[0] for line in odoo], [line[0] for line in lines])
    differ(f"what {name} is searched by", here["search"], first.find(".//form[@class='search']/input[@type='search']").get("placeholder"))
    ways = []
    for link in first.xpath(".//div[@class='filters']//a[not(ancestor::details)]"):
        way = urllib.parse.parse_qs(urllib.parse.urlsplit(link.get("href")).query, keep_blank_values=True)
        ways.append([text(link), link.get("aria-current") is not None, sorted(filter(None, way["filter"][0].split(",")))])
    begins = {of[0] for of in here["filters"] if of[2]}
    differ(f"the filters of {name}", [[caption, is_set, sorted(begins ^ {of})] for of, caption, is_set in here["filters"]], ways)
    plain_ones = {name: at for at, (name, _, _) in enumerate(here["filters"])}
    for way in here["ways"]:
        half, went = first, []
        for at, step in enumerate(way["steps"]):
            what = f"{name} after {went}"
            periods = half.findall(".//div[@class='filters']//details")
            differ(f"the periods of {what}", step["periods"], [[text(of.find("summary")), of.get("class") == "set", [[[text(a), a.get("aria-current") is not None] for a in group.iterfind("a")] for group in of.iterfind("div/p")]] for of in periods])
            differ(f"what {what} finds", step["found"], [int(row.get("id")[1:]) for row in half.iterfind(".//tbody/tr")][:30])
            asked += 1
            if at == len(way["way"]):
                break
            click = way["way"][at]
            went.append(click)
            if len(click) == 1:
                link = half.xpath(".//div[@class='filters']//a[not(ancestor::details)]")[plain_ones[click[0]]]
            else:
                # The client offers them in the order of its options, and by their names.
                link = [a for a in periods[way["periods"].index(click[0])].iterfind(".//a")][way["options"].index(click[1])]
            status, half = page(link.get("href"))
            differ(f"whether {went} is there", 200, status)
            if half is None:
                break
    for chosen, looked, ids in here["narrowed"]:
        _, narrow = page(f"{start}{word}?" + urllib.parse.urlencode({"filter": ",".join(chosen), "search": looked}))
        found = None if narrow is None else [int(row.get("id")[1:]) for row in narrow.iterfind(".//tbody/tr")]
        differ(f"what {name} finds with {chosen} and {looked!r}", ids, found)
        asked += 1
    for id, tabs, changes in here["opened"]:
        status, half = page(f"{start}{word}?open={id}")
        differ(f"whether {id} of {name} opens", 200, status)
        if not of_moves and half is not None:
            compare_card(f"{name} {id}", here["model"], tabs, half.find(".//section[@class='preview card']"))
        changes &= fills
        edit = [] if half is None else [a for a in half.iterfind(".//div[@class='deeds']/a") if a.get("href").startswith("/forms/")]
        differ(f"who changes {id}", changes, len(edit) == 1)
        status, _ = page(f"/forms/{wanted['company']}/{word}/{id}")
        differ(f"who has the form of {id}", 200 if changes else 404, status)
        if not of_moves:
            continue
        found = []
        for tab in [] if half is None else half.iterfind(".//details[@class='lines']"):
            ends = [[text(cell) for cell in row] for row in tab.iterfind(".//table[@class='totals']//tr")]
            for below in tab.findall(".//table[@class='totals']"):
                below.drop_tree()
            of_rows = lambda part: [[text(cell) for cell in row.iterfind("td")] for row in tab.iterfind(f".//{part}/tr")]
            found.append({"caption": text(tab.find("summary")), "columns": [text(cell) for cell in tab.iterfind(".//thead//th")],
                          "lines": of_rows("tbody"), "sums": (of_rows("tfoot") or [[]])[0], "totals": ends})
        plain = lambda cells: [" ".join(cell.split()) for cell in cells]
        tabs = [{**tab, "lines": [plain(row) for row in tab["lines"]], "sums": plain(tab["sums"]), "totals": [plain(row) for row in tab["totals"]]} for tab in tabs]
        differ(f"the tabs of {id}", [tab["caption"] for tab in tabs], [tab["caption"] for tab in found])
        for tab, other in zip(tabs, found):
            for part in ("columns", "lines", "sums", "totals"):
                differ(f"the {part} of {tab['caption']} of {id}", tab[part], other[part])
            of_lines += len(tab["lines"])
    for one, other in zip(odoo, lines):
        differ(f"{name}, move {one[0]}", one, other)
        cells += len(one) - 1
print(f"user {user} in {wanted['language']}: {len(wanted['lists'])} lists, {cells} cells, {asked} times narrowed, {of_lines} lines of moves, {of_fields} fields of others, {differences} differences")
sys.exit(differences > 0)
