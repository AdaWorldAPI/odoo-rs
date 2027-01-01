//! The text of a mail as the form keeps it that sends it.
//!
//! Odoo's templates make the text, and Odoo cleans it when the form takes it
//! over. The templates are compiled here, so what they make is known: a `<div>`
//! with paragraphs, and at its end what the user signs with. That is read here
//! piece by piece and rendered by `body.html` as Odoo's cleaning leaves it. A
//! text with anything else in it is not taken. The message that it is sent as cleans it
//! once more, and writes it as HTML ([`of_message`]). `tests/fixtures/bodies.ndjson` has
//! Odoo's own answers.

use askama::Template;
use percent_encoding::percent_decode_str;

use crate::note::filters;

enum Piece<'a> {
    Text(String),
    Open {
        tag: &'a str,
        attributes: Vec<(&'a str, String)>,
        void: bool,
    },
    Close(&'a str),
}

#[derive(Template)]
#[template(path = "body.html")]
struct Body<'a> {
    style: String,
    before: Vec<Piece<'a>>,
    /// The two dashes and what stands below them. All of it is marked as a
    /// quote. What it stands in is marked too, but only where the line begins
    /// with the dashes: the Czech template has a blank before them.
    signature: Option<(&'a str, Vec<Piece<'a>>)>,
    /// The blanks behind it, and those behind the text.
    after: [String; 2],
    end: String,
    /// Whether it is written as a message keeps it.
    message: bool,
    /// Whether it is words and lines alone, which the cleaning puts into a `<span>`.
    spans: bool,
}

const BLANKS: [char; 3] = [' ', '\t', '\n'];
const SIGNATURE: [&str; 2] = [
    "<div data-o-mail-quote=\"1\">",
    "<br data-o-mail-quote=\"1\"/>",
];
/// What may stand within a line. Any other of these begins a block.
const INLINE: [&str; 6] = ["a", "b", "br", "img", "span", "strong"];

/// What this HTML says, where it is written as Odoo's templates and Odoo's
/// cleaning write it.
fn unescaped(written: &str) -> Option<String> {
    const NAMED: [(&str, char); 7] = [
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&#39;", '\''),
        ("&#34;", '"'),
        ("&quot;", '"'),
        ("&nbsp;", '\u{a0}'),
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
        if matches!(c, '<' | '>') || (c.is_control() && !BLANKS.contains(&c)) {
            return None;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}

/// A text in which nothing looks like a quote or a signature: Odoo takes a line
/// for one that begins with `>` or with two dashes.
fn said(written: &str) -> Option<String> {
    let text = unescaped(written)?;
    let quotes = |line: &str| line.starts_with('>') || line.starts_with("--");
    (!text.split(['\n', '\r']).any(quotes)).then_some(text)
}

/// Whether the cleaning may see a scheme in this that runs something, wherever it
/// stands. It looks for one in a link after decoding it and leaving the blanks
/// out, a plus among them, and takes no notice of case.
fn runs(value: &str) -> bool {
    const SCHEMES: [&str; 7] = [
        "javascript:",
        "jscript:",
        "livescript:",
        "vbscript:",
        "data:",
        "about:",
        "mocha:",
    ];
    let spaced = value.replace('+', " ");
    let decoded = percent_decode_str(&spaced).decode_utf8_lossy();
    let kept = decoded
        .chars()
        .filter(|c| !c.is_whitespace() && !c.is_control());
    // Python takes these for an s and an i where case does not count.
    let letters = kept.map(|c| match c {
        'ſ' => 's',
        'ı' | 'İ' => 'i',
        c => c.to_ascii_lowercase(),
    });
    let letters: String = letters.collect();
    SCHEMES.iter().any(|scheme| letters.contains(scheme))
}

/// An attribute that the cleaning has nothing to say about.
fn attribute(tag: &str, name: &str, written: &str) -> Option<String> {
    let value = unescaped(written)?;
    let simple = |others: &str| {
        let fits = |c: char| c.is_ascii_alphanumeric() || others.contains(c);
        value.chars().all(fits)
    };
    let fits = match (tag, name) {
        // No `url()`, no `expression()`, and nothing that hides one.
        (_, "style") => simple(" :;,.#%-!"),
        ("a", "href") | ("img", "src") => {
            let known = ["http://", "https://"].iter().any(|s| value.starts_with(s));
            // One scheme, and nothing that is taken off its ends.
            known && simple("/:?#&=.,-_~%+@") && value.matches(':').count() < 3
        }
        _ => false,
    };
    (fits && !value.is_empty() && !runs(&value)).then_some(value)
}

/// `name="value"` after `name="value"`.
fn attributes<'a>(tag: &str, mut written: &'a str) -> Option<Vec<(&'a str, String)>> {
    let mut all: Vec<(&str, String)> = Vec::new();
    while !written.is_empty() {
        let (name, rest) = written.strip_prefix(' ')?.split_once("=\"")?;
        let (value, rest) = rest.split_once('"')?;
        if all.iter().any(|(known, _)| *known == name) {
            return None;
        }
        all.push((name, attribute(tag, name, value)?));
        written = rest;
    }
    Some(all)
}

/// The pieces of a text whose elements all end in it, or, with `paragraph`, of
/// one that leaves a `<p>` open.
fn pieces(mut text: &str, paragraph: bool) -> Option<Vec<Piece<'_>>> {
    let mut out = Vec::new();
    let mut open: Vec<&str> = Vec::new();
    while !text.is_empty() {
        let end = text.find('<').unwrap_or(text.len());
        if end > 0 {
            out.push(Piece::Text(said(&text[..end])?));
            text = &text[end..];
            continue;
        }
        let (written, rest) = text[1..].split_once('>')?;
        text = rest;
        if let Some(tag) = written.strip_prefix('/') {
            // Of an element with nothing in it lxml makes one that ends itself.
            let empty = matches!(out.last(), Some(Piece::Open { void: false, .. }));
            if open.pop() != Some(tag) || empty {
                return None;
            }
            out.push(Piece::Close(tag));
            continue;
        }
        let name = written.find([' ', '/']).unwrap_or(written.len());
        let (tag, rest) = written.split_at(name);
        let void = matches!(tag, "br" | "img");
        let rest = if void {
            rest.strip_suffix('/').unwrap_or(rest)
        } else {
            rest
        };
        let inline = INLINE.contains(&tag);
        // A paragraph ends where a block begins, and a link in a link.
        let fits = match open.last() {
            None | Some(&"div") => inline || matches!(tag, "div" | "p"),
            Some(_) => inline && !(tag == "a" && open.contains(&"a")),
        };
        if !fits {
            return None;
        }
        out.push(Piece::Open {
            tag,
            attributes: attributes(tag, rest)?,
            void,
        });
        if !void {
            open.push(tag);
        }
    }
    if paragraph {
        if open != ["p"] || matches!(out.last(), Some(Piece::Open { void: false, .. })) {
            return None;
        }
        out.push(Piece::Close("p"));
        return Some(out);
    }
    open.is_empty().then_some(out)
}

/// What this says, if there is nothing in it to see.
fn blank(written: &str) -> Option<String> {
    let text = unescaped(written)?;
    let is_blank = |c: char| BLANKS.contains(&c) || c == '\u{a0}';
    text.chars().all(is_blank).then_some(text)
}

/// The text that one of Odoo's templates made.
fn made(text: &str) -> Option<Body<'_>> {
    let (inner, end) = text.strip_prefix("<div style=\"")?.rsplit_once("</div>")?;
    let end = blank(end)?;
    let (style, inner) = inner.split_once("\">")?;
    let style = attribute("div", "style", style)?;
    let [begin, line] = SIGNATURE;
    let body = match inner.split_once(begin) {
        None => Body {
            style,
            before: pieces(inner, false)?,
            signature: None,
            after: Default::default(),
            end,
            message: false,
            spans: false,
        },
        // It stands in a paragraph, which cannot have a block in it and ends
        // before it. Its own end then has nothing to end.
        Some((before, rest)) => {
            let (dashes, rest) = rest.split_once(line)?;
            if !matches!(dashes, "--" | " --") {
                return None;
            }
            let (rest, behind) = rest.rsplit_once("</p>")?;
            let (signature, blanks) = rest.rsplit_once("</div>")?;
            Body {
                style,
                before: pieces(before, true)?,
                signature: Some((dashes, pieces(signature, false)?)),
                after: [blank(blanks)?, blank(behind)?],
                end,
                message: false,
                spans: false,
            }
        }
    };
    let nothing = matches!(&body.signature, Some((_, pieces)) if pieces.is_empty());
    (!body.before.is_empty() && !nothing).then_some(body)
}

/// What Odoo keeps of the text that one of its templates made, and `None` for a
/// text with something else in it. What it kept stays as it is.
pub fn cleaned(text: &str) -> Option<String> {
    match made(text) {
        Some(body) => body.render().ok(),
        None => {
            let unmarked = unmarked(text)?;
            let mut body = signed(text, &unmarked)?;
            body.message = false;
            // A mark somewhere else would be another text.
            body.render().ok().filter(|kept| kept == text)
        }
    }
}

/// What somebody signs with in a text that Odoo has marked, without the marks.
fn unmarked(text: &str) -> Option<String> {
    const MARK: &str = " data-o-mail-quote=\"1\"";
    let (_, inner) = text.split_once('>')?;
    let (inner, _) = inner.rsplit_once("</div>")?;
    let (.., signature, _) = parts(inner)?;
    let opened = signature.matches('<').count() - signature.matches("</").count();
    (signature.matches(MARK).count() == opened).then(|| signature.replace(MARK, ""))
}

/// A text with a signature as [`cleaned`] leaves it. `unmarked` is its signature without
/// what marks it as a quote.
fn signed<'a>(text: &'a str, unmarked: &'a str) -> Option<Body<'a>> {
    let (inner, end) = text.strip_prefix("<div style=\"")?.rsplit_once("</div>")?;
    let (style, inner) = inner.split_once('"')?;
    let whole = inner.strip_prefix(" data-o-mail-quote-container=\"1\"");
    let inner = whole.unwrap_or(inner).strip_prefix('>')?;
    let (before, _, dashes, _, blanks) = parts(inner)?;
    if whole.is_some() != (dashes == "--") {
        return None;
    }
    Some(Body {
        style: attribute("div", "style", style)?,
        before: pieces(before, false)?,
        signature: Some((dashes, pieces(unmarked, false)?)),
        after: [blank(blanks)?, String::new()],
        end: blank(end)?,
        message: true,
        spans: false,
    })
}

/// What stands before a signature, its begin with the two dashes, these alone, what
/// somebody signs with, and what stands behind it.
fn parts(inner: &str) -> Option<(&str, &str, &str, &str, &str)> {
    let [begin, line] = SIGNATURE;
    let (before, rest) = inner.split_once(begin)?;
    let (dashes, rest) = rest.split_once(line)?;
    let (signature, blanks) = rest.rsplit_once("</div>")?;
    matches!(dashes, "--" | " --").then_some((before, begin, dashes, signature, blanks))
}

/// A style as a message keeps it. Of one that no template has it is not known whether
/// it stays.
fn restyled(style: &str) -> Option<String> {
    const STAY: [&str; 13] = [
        "background-color",
        "color",
        "font-family",
        "font-size",
        "font-style",
        "font-weight",
        "line-height",
        "margin",
        "margin-top",
        "padding",
        "text-align",
        "text-decoration",
        "width",
    ];
    let mut all: Vec<(&str, &str)> = Vec::new();
    for one in style.split(';').filter(|one| !one.trim().is_empty()) {
        let (name, value) = one.split_once(':')?;
        let (name, value) = (name.trim(), value.trim_start());
        if !STAY.contains(&name) || value.is_empty() || all.iter().any(|(of, _)| *of == name) {
            return None;
        }
        all.push((name, value));
    }
    let all = all.iter().map(|(name, value)| format!("{name}:{value}"));
    let all: Vec<String> = all.collect();
    (!all.is_empty()).then(|| all.join("; "))
}

fn restyle(pieces: &mut [Piece<'_>]) -> Option<()> {
    for piece in pieces {
        if let Piece::Open { attributes, .. } = piece {
            for (_, style) in attributes.iter_mut().filter(|(name, _)| *name == "style") {
                *style = restyled(style)?;
            }
        }
    }
    Some(())
}

/// What a message keeps that tells somebody that a record is theirs
/// (`mail.message_user_assigned`): words and ends of lines, and nothing else.
pub fn of_assignment(text: &str) -> Option<String> {
    let text = text.trim_start_matches(BLANKS);
    if !text.starts_with("<span>") {
        return None;
    }
    let mut before = pieces(text, false)?;
    let plain = |piece: &Piece<'_>| match piece {
        Piece::Open { tag, .. } | Piece::Close(tag) => matches!(*tag, "span" | "br"),
        Piece::Text(_) => true,
    };
    if !before.iter().all(plain) {
        return None;
    }
    restyle(&mut before)?;
    let body = Body {
        style: String::new(),
        before,
        signature: None,
        after: Default::default(),
        end: String::new(),
        message: true,
        spans: true,
    };
    body.render().ok()
}

/// What the message keeps that a mail is sent as, of the text as it was made or as
/// [`cleaned`] left it.
pub fn of_message(text: &str) -> Option<String> {
    let kept = cleaned(text)?;
    let unmarked = unmarked(&kept);
    let mut body = match &unmarked {
        Some(unmarked) => signed(&kept, unmarked)?,
        None => made(&kept)?,
    };
    body.message = true;
    body.style = restyled(&body.style)?;
    restyle(&mut body.before)?;
    if let Some((_, signature)) = &mut body.signature {
        restyle(signature)?;
    }
    body.render().ok()
}
