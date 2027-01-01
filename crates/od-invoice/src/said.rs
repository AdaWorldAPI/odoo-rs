//! What is said of a record in its chatter, as the HTML that Odoo keeps of it.
//!
//! Odoo's methods make such a text of markup that escapes what it takes in,
//! and Odoo cleans it with lxml when it is written, which is not here. What
//! the compiled methods make is of few shapes: a text, links to records as
//! `_get_html_link` writes them, a line break, and the one frame around a
//! message that a record is created with. What the window of a payment says of
//! instalments is made the same way, and so is what became of a field of a partner. Those are read here into a composed document of
//! `ogar-doc-ir` and rendered by `said.html` as Odoo's cleaning leaves them.
//! `tests/fixtures/said.ndjson` holds Odoo's own answers.

use askama::Template;
use ogar_doc_ir::compose::{ObjectRef, ObjectSlot, ResolutionMode};

/// What frames a message.
#[derive(Clone, Copy, PartialEq)]
enum Frame {
    /// Nothing: one link and at most blanks after it.
    None,
    /// `<p>`: it begins with a text.
    Paragraph,
    /// `<span>`: it begins with a link and has more.
    Span,
    /// The frame of a message that a record is created with.
    Notification,
}

/// A part of a message, in the terms of a composed document: a run of text,
/// or the slot of a record with the name that the record had when it was
/// written, which is what its link shows.
enum Part {
    Text(String),
    Link {
        slot: Box<ObjectSlot>,
        title: String,
    },
    /// `<br/>`, which Odoo keeps as `<br>`.
    Break,
    /// What somebody presses in the window of a payment to pay another amount.
    Switch(String),
}

#[derive(Template)]
#[template(path = "said.html")]
struct Said {
    frame: Frame,
    parts: Vec<Part>,
}

/// What a field of a partner was and is for one company, which Odoo writes where that is
/// not tracked.
#[derive(Template)]
#[template(path = "change.html")]
struct Change {
    old: String,
    new: String,
    field: String,
    company: String,
}

mod filters {
    pub use crate::note::filters::text;
}

const OPEN: &str = "<div summary=\"o_mail_notification\"><p>";
const CLOSE: &str = "</p></div>";
const SWITCH: &str = "<span class=\"installments_switch_button btn btn-link p-0 align-baseline\">";

/// The text that `markupsafe.escape` wrote `written` of, when it wrote it.
fn unescaped(written: &str) -> Option<String> {
    const NAMED: [(&str, char); 5] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&#39;", '\''),
        ("&#34;", '"'),
    ];
    let mut out = String::with_capacity(written.len());
    let mut rest = written;
    while let Some(c) = rest.chars().next() {
        if c == '&' {
            let (name, of) = NAMED.iter().find(|(name, _)| rest.starts_with(name))?;
            out.push(*of);
            rest = &rest[name.len()..];
            continue;
        }
        // What is escaped has none of these, and lxml reads a control
        // character or a return in its own way.
        if matches!(c, '<' | '>' | '\'' | '"' | '\r') || (c.is_control() && c != '\n' && c != '\t')
        {
            return None;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}

/// A link as `_get_html_link` writes it, and what follows it.
fn link(text: &str) -> Option<(Part, &str)> {
    let rest = text.strip_prefix("<a href=# data-oe-model='")?;
    let (model, rest) = rest.split_once("' data-oe-id='")?;
    let (id, rest) = rest.split_once("'>")?;
    let (title, rest) = rest.split_once("</a>")?;
    let named = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_';
    let numbered = !id.is_empty() && id.len() < 10 && id.chars().all(|c| c.is_ascii_digit());
    if model.is_empty() || !model.chars().all(named) || !numbered {
        return None;
    }
    let target = ObjectRef {
        app: "odoo".to_owned(),
        class: model.to_owned(),
        id: id.to_owned(),
    };
    let slot = ObjectSlot {
        target,
        class_view: format!("{model}.link"),
        field_mask: 0,
        wide_mask_words: Vec::new(),
        resolution: ResolutionMode::Live,
        fallback: None,
    };
    let title = unescaped(title)?;
    Some((
        Part::Link {
            slot: Box::new(slot),
            title,
        },
        rest,
    ))
}

/// The texts and links of a message, in their order.
fn parts(mut text: &str) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    while !text.is_empty() {
        let end = text.find('<').unwrap_or(text.len());
        if end > 0 {
            let run = unescaped(&text[..end])?;
            parts.push(Part::Text(run));
            text = &text[end..];
            continue;
        }
        if let Some(rest) = text.strip_prefix("<br/>") {
            parts.push(Part::Break);
            text = rest;
            continue;
        }
        if let Some(rest) = text.strip_prefix(SWITCH) {
            // In Hindi Odoo's text ends it before it begins. lxml leaves the end out
            // and closes at the end of the text what is still open.
            let (caption, rest) = rest.split_once("</span>").unwrap_or((rest, ""));
            parts.push(Part::Switch(unescaped(caption)?));
            text = rest;
            continue;
        }
        if let Some(rest) = text.strip_prefix("</span>") {
            text = rest;
            continue;
        }
        let (object, rest) = link(text)?;
        parts.push(object);
        text = rest;
    }
    Some(parts)
}

/// The change that a text tells of, when it is written as Odoo writes one.
fn change(text: &str) -> Option<Change> {
    // What ends each of the things that it tells, and the tags after that.
    const AROUND: [(&str, &[&str]); 4] = [
        (
            "</span>",
            &[
                "<i class='o-mail-Message-trackingSeparator fa fa-long-arrow-right mx-1 text-600'/>",
                "<span class='o-mail-Message-trackingNew me-1 fw-bold text-info'>",
            ],
        ),
        (
            "</span>",
            &["<span class='o-mail-Message-trackingField ms-1 fst-italic text-muted'>("],
        ),
        (
            ")</span>",
            &["<span class='o-mail-Message-trackingCompany ms-1 fst-italic text-muted'>("],
        ),
        (")</span>", &["</li>", "</ul>"]),
    ];
    const BEFORE: &[&str] = &[
        "<ul>",
        "<li>",
        "<span class='o-mail-Message-trackingOld me-1 px-1 text-muted fw-bold'>",
    ];
    // Each tag can stand on a line of its own. What it tells stays as it is.
    fn after<'a>(text: &'a str, tags: &[&str]) -> Option<&'a str> {
        tags.iter().try_fold(text, |text, tag| {
            text.trim_start_matches([' ', '\n']).strip_prefix(tag)
        })
    }
    let mut rest = after(text, BEFORE)?;
    let mut next = |(end, tags): (&str, &[&str])| {
        let (written, more) = rest.split_once(end)?;
        rest = after(more, tags)?;
        unescaped(written)
    };
    let change = Change {
        old: next(AROUND[0])?,
        new: next(AROUND[1])?,
        field: next(AROUND[2])?,
        company: next(AROUND[3])?,
    };
    let rest = rest.trim_matches([' ', '\n']);
    // Odoo takes a line that begins so for a quote.
    let quotes = |said: &String| said.starts_with('>') || said.starts_with("--");
    let quotes = quotes(&change.old) || quotes(&change.new);
    (rest.is_empty() && !quotes).then_some(change)
}

/// What Odoo keeps of a message that is of the shapes above, and `None` for
/// any other text.
pub fn cleaned(text: &str) -> Option<String> {
    if let Some(change) = change(text) {
        return change.render().ok();
    }
    let framed = text
        .strip_prefix(OPEN)
        .and_then(|rest| rest.strip_suffix(CLOSE));
    let (frame, parts) = match framed {
        Some(inner) => (Frame::Notification, vec![Part::Text(unescaped(inner)?)]),
        None => {
            // lxml drops the blanks that a text begins with, which a
            // no-break space is not one of.
            let blanks = |c: char| matches!(c, ' ' | '\t' | '\n');
            let parts = parts(text.trim_start_matches(blanks))?;
            // What follows a lone link counts as nothing when Python strips
            // it away, and that takes a no-break space too.
            let stripped = |c: char| blanks(c) || c == '\u{a0}';
            let blank =
                |part: &Part| matches!(part, Part::Text(text) if text.chars().all(stripped));
            let frame = match &*parts {
                [] => return Some(String::new()),
                [Part::Text(_), ..] => Frame::Paragraph,
                [_] => Frame::None,
                [_, after] if blank(after) => Frame::None,
                _ => Frame::Span,
            };
            (frame, parts)
        }
    };
    (Said { frame, parts }).render().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_of_a_known_shape_is_not_cleaned() {
        for other in [
            "<b>bold</b>",
            "a & b",
            "a <a href=\"#\">b</a>",
            "<a href=# data-oe-model='Res.Partner' data-oe-id='1'>x</a>",
            "<a href=# data-oe-model='res.partner' data-oe-id='x'>x</a>",
            "a\rb",
            "it's",
            "<div summary=\"o_mail_notification\"><p>a<b>c</p></div>",
        ] {
            assert_eq!(cleaned(other), None, "{other}");
        }
    }
}
