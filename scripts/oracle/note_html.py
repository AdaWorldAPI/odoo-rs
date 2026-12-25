# A note as a composed document (`doc-compose.v1` of ogar-doc-ir), and the HTML
# that a user's editor would send to Odoo for it. Odoo cleans what it is sent;
# od-edit renders the same document with its own template, and the two are
# compared in the database.


def note_document(rng, texts):
    """A document of paragraphs and sections with texts from `texts`."""
    nodes = [None]

    def add(node):
        nodes.append(node)
        return len(nodes) - 1

    def paragraph():
        runs = [add({"kind": "text", "text": texts(rng)}) for _ in range(rng.choice([0, 1, 1, 1, 2, 3]))]
        return add({"kind": "paragraph", "children": runs})

    def section(depth):
        heading = add({"kind": "text", "text": texts(rng)}) if rng.random() < 0.8 else None
        children = [section(depth + 1) if depth < 3 and rng.random() < 0.2 else paragraph() for _ in range(rng.choice([0, 1, 2]))]
        return add({"kind": "section", "heading": heading, "children": children})

    children = [section(0) if rng.random() < 0.25 else paragraph() for _ in range(rng.choice([1, 1, 2, 3]))]
    nodes[0] = {"kind": "document", "children": children}
    return {"version": "doc-compose.v1", "nodes": nodes, "root": 0}


def note_html(document):
    """The HTML of a document: a paragraph is `<p>`, a heading `<h2>` and below."""
    nodes = document["nodes"]

    def text(run):
        return nodes[run]["text"].replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")

    def block(at, level):
        node = nodes[at]
        if node["kind"] == "paragraph":
            return "<p>" + "".join(text(run) for run in node["children"]) + "</p>"
        heading = "" if node["heading"] is None else f"<h{level}>{text(node['heading'])}</h{level}>"
        return heading + "".join(block(child, level + 1) for child in node["children"])

    return "".join(block(child, 2) for child in nodes[document["root"]]["children"])
