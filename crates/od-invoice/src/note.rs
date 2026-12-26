//! A note on an invoice, given as a document and written as the HTML that
//! Odoo keeps of it.
//!
//! Odoo cleans the text of such a field with lxml, which is not here. A note is
//! therefore not given as HTML but as a composed document of `ogar-doc-ir`
//! (`doc-compose.v1`: sections, paragraphs and runs of text), and the template
//! `note.html` renders it. What it renders is what Odoo's cleaning leaves as it
//! is, which `tests/fixtures/notes.ndjson` holds Odoo's own answers for.

use askama::Template;
use ogar_doc_ir::compose::{self, DocCompose, DocNode, NodeId};
use serde_json::Value as Json;

/// A block of a note, in the order of the document.
enum Block {
    /// A heading and its level, 2 for a section of the document itself.
    Heading(u8, String),
    /// A paragraph: its runs of text.
    Paragraph(Vec<String>),
}

#[derive(Template)]
#[template(path = "note.html")]
struct Note {
    blocks: Vec<Block>,
}

pub(crate) mod filters {
    /// The text of a run as HTML has it: libxml2 writes these three as
    /// references and a no-break space as Odoo then names it, and nothing else.
    pub fn text(run: &str) -> askama::Result<String> {
        let mut out = String::with_capacity(run.len());
        for c in run.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '\u{a0}' => out.push_str("&nbsp;"),
                c => out.push(c),
            }
        }
        Ok(out)
    }
}

/// Whether a text is what the template renders of some document: blocks of
/// `<p>` and `<h2>` to `<h6>` with nothing but text in them, written as
/// [`filters::text`] writes it. Odoo's cleaning leaves such a text as it is,
/// whoever rendered it and when, so a record that is copied keeps its note.
pub fn is_rendered(text: &str) -> bool {
    const BLOCKS: [(&str, &str); 6] = [
        ("<p>", "</p>"),
        ("<h2>", "</h2>"),
        ("<h3>", "</h3>"),
        ("<h4>", "</h4>"),
        ("<h5>", "</h5>"),
        ("<h6>", "</h6>"),
    ];
    let mut rest = text;
    while !rest.is_empty() {
        let block = BLOCKS
            .iter()
            .find_map(|(open, close)| Some((rest.strip_prefix(open)?, close)));
        let Some((after, close)) = block else {
            return false;
        };
        let Some(end) = after.find('<') else {
            return false;
        };
        if !is_text(&after[..end]) {
            return false;
        }
        match after[end..].strip_prefix(close) {
            Some(after) => rest = after,
            None => return false,
        }
    }
    true
}

/// Whether [`filters::text`] could have written this of a run that [`run`]
/// takes.
fn is_text(written: &str) -> bool {
    let mut rest = written;
    while let Some(at) = rest.find('&') {
        let named = ["&amp;", "&lt;", "&gt;", "&nbsp;"];
        match named.iter().find_map(|name| rest[at..].strip_prefix(name)) {
            Some(after) => rest = after,
            None => return false,
        }
    }
    !written.contains(['>', '\u{a0}']) && run(written).is_ok()
}

/// Whether a value of an action is a document, and not a text or a number.
pub fn is_document(value: &Json) -> bool {
    value.get("version").and_then(Json::as_str) == Some(compose::DOC_COMPOSE_VERSION)
}

/// The HTML of a document, or why it has none.
pub fn html(document: &Json) -> Result<String, String> {
    let doc = compose::from_json(&document.to_string()).map_err(|e| e.to_string())?;
    let mut blocks = Vec::new();
    let DocNode::Document { children } = node(&doc, doc.root) else {
        return Err("a note begins with a document".to_owned());
    };
    for child in children {
        block(&doc, *child, 2, &mut blocks)?;
    }
    (Note { blocks }).render().map_err(|e| e.to_string())
}

fn node(doc: &DocCompose, id: NodeId) -> &DocNode {
    // The gate of `ogar-doc-ir` has checked that every id is in the document.
    &doc.nodes[id.0 as usize]
}

fn block(doc: &DocCompose, id: NodeId, level: u8, blocks: &mut Vec<Block>) -> Result<(), String> {
    match node(doc, id) {
        DocNode::Section { heading, children } => {
            if level > 6 {
                return Err("a section within five others".to_owned());
            }
            if let Some(heading) = heading {
                let DocNode::Text { text } = node(doc, *heading) else {
                    return Err("a heading that is not a text".to_owned());
                };
                blocks.push(Block::Heading(level, run(text)?));
            }
            for child in children {
                block(doc, *child, level + 1, blocks)?;
            }
        }
        DocNode::Paragraph { children } => {
            let mut runs = Vec::new();
            for child in children {
                match node(doc, *child) {
                    DocNode::Text { text } => runs.push(run(text)?),
                    DocNode::ObjectSlot { .. } => {
                        return Err("an object within a note".to_owned());
                    }
                    _ => return Err("a block within a paragraph".to_owned()),
                }
            }
            blocks.push(Block::Paragraph(runs));
        }
        DocNode::Text { .. } => return Err("a text outside of a paragraph".to_owned()),
        DocNode::ObjectSlot { .. } => return Err("an object within a note".to_owned()),
        DocNode::Document { .. } => return Err("a document within a document".to_owned()),
    }
    Ok(())
}

/// A run of text that HTML keeps as it is. A line ends its paragraph, and the
/// parser drops the other control characters.
fn run(text: &str) -> Result<String, String> {
    let kept = |c: char| c == '\t' || (c >= ' ' && c != '\u{fffe}' && c != '\u{ffff}');
    match text.chars().find(|c| !kept(*c)) {
        Some(c) => Err(format!(
            "the character U+{:04X} in a text of a note",
            u32::from(c)
        )),
        None => Ok(text.to_owned()),
    }
}
