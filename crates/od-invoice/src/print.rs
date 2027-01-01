//! A document of Odoo as a PDF. Odoo gives its HTML to `wkhtmltopdf`; here it is
//! read as an observed page of `ogar-doc-ir`, and `ogar-render-ferroreport`
//! prints that.
//!
//! Odoo's template says what there is, this module only where: the parts that
//! Odoo's layouts name (`header`, `footer`, `article`, and in the DIN 5008
//! letter `address` and `information_block`), the columns of Bootstrap's grid,
//! and tables, whose columns are as wide as what is in them. No text is made
//! here, and none is left out but what Odoo's styles hide in print.

use std::cell::RefCell;
use std::collections::BTreeMap;

use ferroreport::fonts::{FaceData, FontSet};
use ferroreport::model::FontSpec;
use ferroreport::pdf::{Attachment, PdfA};
use ogar_doc_ir::area::{self, AreaMap};
use ogar_doc_ir::layout::{
    Align, CellLayout, DocTheme, Line, Margins, Mm10, Orientation, PageFormat, PageFurniture, Pt10,
    RegionLayout, Rgb, StyleRoles, TextStyle, Token, DOC_THEME_VERSION,
};
use ogar_doc_ir::{
    BBoxRail, DocIr, DocPage, Geometry, Provenance, Rail, Region, RegionKind, TableCell,
    DOC_IR_VERSION,
};
use ogar_render_ferroreport::{page_to_pdf, BrandAsset};
use scraper::{ElementRef, Html, Node};
use sha2::{Digest, Sha256};

/// What Odoo's paper format says, in millimetres. A page on its side is wider
/// than it is high.
#[derive(Debug, Clone, PartialEq)]
pub struct Paper {
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

/// The size of a document's text, in points, as Odoo's styles have it.
const SIZE: f64 = 9.0;
/// Steps of the page, across and down.
const TILE: f64 = 256.0;
/// The font that `ferroreport` brings.
const FONT: &str = "DejaVu Sans";

thread_local! {
    static FONTS: RefCell<FontSet> = RefCell::new(FontSet::new());
}

/// Millimetres of a point.
const POINT: f64 = 25.4 / 72.0;

/// How a text looks: what its element and those around it say.
#[derive(Debug, Clone, PartialEq)]
struct Look {
    /// Tenths of a point.
    size: u16,
    bold: bool,
    italic: bool,
    muted: bool,
    align: Align,
    /// A rule above, and one below.
    rules: (bool, bool),
}

impl Look {
    const PLAIN: Look = Look {
        size: (SIZE * 10.0) as u16,
        bold: false,
        italic: false,
        muted: false,
        align: Align::Left,
        rules: (false, false),
    };

    /// What an element makes of it.
    fn inside(&self, e: ElementRef) -> Look {
        let mut look = Look {
            rules: (false, false),
            ..self.clone()
        };
        let sized = |times: f64| (f64::from(self.size) * times).round() as u16;
        match e.value().name() {
            "strong" | "b" | "th" => look.bold = true,
            "i" | "em" => look.italic = true,
            "small" => look.size = sized(0.85),
            "h1" => look.size = sized(1.8),
            "h2" => look.size = sized(1.55),
            "h3" => look.size = sized(1.3),
            "h4" | "h5" => look.size = sized(1.15),
            _ => {}
        }
        for class in e.value().classes() {
            match class {
                "fw-bold" | "fw-bolder" | "o_total" => look.bold = true,
                "fst-italic" => look.italic = true,
                "text-muted" | "o_company_tagline" => look.muted = true,
                "small" => look.size = sized(0.8),
                "text-end" => look.align = Align::Right,
                "text-center" => look.align = Align::Center,
                "text-start" => look.align = Align::Left,
                _ => {}
            }
        }
        look
    }

    fn name(&self) -> String {
        let of = |on: bool, name: &str| {
            if on {
                format!("-{name}")
            } else {
                String::new()
            }
        };
        let align = match self.align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "justify",
        };
        let marks = [
            of(self.bold, "bold"),
            of(self.italic, "italic"),
            of(self.muted, "muted"),
            of(self.rules.0, "above"),
            of(self.rules.1, "below"),
        ];
        format!("{}{}-{align}", self.size, marks.concat())
    }

    fn style(&self) -> TextStyle {
        let gray = |v| Rgb { r: v, g: v, b: v };
        let line = Line {
            width: Pt10(5),
            color: gray(0x55),
        };
        TextStyle {
            name: self.name(),
            font_family: Some(FONT.into()),
            size: Some(Pt10(self.size.max(1))),
            bold: Some(self.bold),
            italic: Some(self.italic),
            color: Some(gray(if self.muted { 0x6c } else { 0x21 })),
            align: Some(self.align),
            border_top: self.rules.0.then_some(line),
            border_bottom: self.rules.1.then_some(line),
        }
    }

    fn face<T>(&self, of: impl FnOnce(&FaceData) -> T) -> T {
        FONTS.with_borrow_mut(|fonts| {
            let id = fonts.resolve(&FontSpec {
                name: FONT.into(),
                size: f32::from(self.size) / 10.0,
                bold: self.bold,
                italic: self.italic,
                underline: false,
                strike: false,
                pdf_font: None,
            });
            of(fonts.face(id))
        })
    }

    /// The width of a line in steps of the page.
    fn width(&self, line: &str, page: f64) -> f64 {
        let points = self.face(|face| face.fill_width(line, f32::from(self.size) / 10.0));
        f64::from(points) * POINT / page * TILE
    }

    /// The first letter of a text that the font does not have.
    fn unknown(&self, text: &str) -> Option<char> {
        // What says how others are written takes no place itself.
        let silent = |c: char| {
            c.is_whitespace()
                || c.is_control()
                || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}')
                || matches!(c, '\u{2060}'..='\u{2069}' | '\u{feff}')
        };
        let mut letters = text.chars().filter(|c| !silent(*c));
        self.face(|face| letters.find(|c| !face.has_glyph(*c)))
    }

    /// The height of a line, as the renderer has it with its padding.
    fn height(&self) -> f64 {
        (f64::from(self.size) / 10.0 * 1.4 + 4.0).ceil() * POINT
    }
}

/// A piece of the flow: what stands below what is before it.
#[derive(Debug, Clone)]
enum Piece {
    Text(String, Look),
    /// Rows of cells: the text, how it looks, the first column and the one after
    /// the last. The columns end where `ends` says.
    Table {
        rows: Vec<Vec<Cell>>,
        header: bool,
    },
    /// The key of a picture, and how high it is at most.
    Picture(String, f64),
}

#[derive(Debug, Clone)]
struct Cell {
    text: String,
    look: Look,
    from: u8,
    to: u8,
}

/// A cell of a table with the columns that it has: the first, and how many.
struct Held {
    text: String,
    look: Look,
    from: usize,
    span: usize,
}

/// A piece with its place: the steps across, and the millimetres above it.
#[derive(Debug, Clone)]
struct Laid {
    piece: Piece,
    from: u8,
    to: u8,
    above: f64,
}

struct Reader {
    /// The width of the page in millimetres.
    page: f64,
    laid: Vec<Laid>,
    /// Each picture by its key.
    pictures: BTreeMap<String, Vec<u8>>,
    /// The space that is due above what comes next.
    due: f64,
    /// Whether this is the letter of DIN 5008, whose styles hide what it says
    /// elsewhere.
    letter: bool,
    /// The line with the number of the page, and how it looks.
    paging: Option<(Vec<Token>, Look)>,
}

/// What an element is for its place.
fn is(e: ElementRef, class: &str) -> bool {
    e.value().classes().any(|c| c == class)
}

fn children(e: ElementRef) -> impl Iterator<Item = ElementRef> {
    e.children().filter_map(ElementRef::wrap)
}

/// Whether an element stands for itself, below what is before it.
fn is_block(e: ElementRef) -> bool {
    const BLOCKS: [&str; 24] = [
        "div",
        "p",
        "h1",
        "h2",
        "h3",
        "h4",
        "h5",
        "h6",
        "ul",
        "ol",
        "li",
        "address",
        "section",
        "table",
        "hr",
        "img",
        "blockquote",
        "pre",
        "main",
        "article",
        "header",
        "footer",
        "dl",
        "tr",
    ];
    BLOCKS.contains(&e.value().name()) || is(e, "d-block") || children(e).any(is_block)
}

/// The space that Bootstrap's class puts there, in millimetres.
fn space(e: ElementRef, side: char) -> f64 {
    const STEPS: [f64; 6] = [0.0, 1.0, 2.0, 4.0, 6.0, 10.0];
    let step = e.value().classes().find_map(|class| {
        let of = class.strip_prefix(['m'])?;
        let of = of.strip_prefix([side, 'y'])?.strip_prefix('-')?;
        STEPS.get(of.parse::<usize>().ok()?)
    });
    let own = match (e.value().name(), side) {
        ("p" | "h1" | "h2" | "h3", 'b') => 2.0,
        ("h2", 't') => 4.0,
        ("table", 'b') if is(e, "table") => 4.0,
        _ => 0.0,
    };
    step.copied().unwrap_or(own)
}

/// The twelfths that a class such as `col-6` or `offset-1` says.
/// For what is as wide as the screen says, it is what a wide one has.
fn twelfths(e: ElementRef, prefix: &str) -> Option<f64> {
    let of = |prefix: &str| {
        let of = |class: &str| class.strip_prefix(prefix)?.parse::<f64>().ok();
        e.value().classes().find_map(of)
    };
    of(&format!("{prefix}md-")).or_else(|| of(prefix))
}

/// The text of an element, with a line break only where it has one.
#[derive(Default)]
struct Words {
    text: String,
    /// Its letters, and those of them that are bold.
    letters: (usize, usize),
    look: Option<Look>,
    gap: bool,
}

impl Words {
    fn add(&mut self, text: &str, look: &Look) {
        for c in text.chars() {
            if c.is_ascii_whitespace() {
                self.gap = true;
                continue;
            }
            if self.gap && !self.text.is_empty() && !self.text.ends_with('\n') {
                self.text.push(' ');
            }
            self.gap = false;
            self.text.push(c);
            self.letters.0 += 1;
            self.letters.1 += usize::from(look.bold);
            self.look.get_or_insert_with(|| look.clone());
        }
    }

    fn broken(&mut self) {
        self.gap = false;
        self.text.push('\n');
    }

    /// The text and its look. It has one: that of its first letter, and it is
    /// bold when all of it is.
    fn taken(&mut self) -> Option<(String, Look)> {
        let words = std::mem::take(self);
        let mut look = words.look?;
        look.bold = words.letters.0 == words.letters.1;
        Some((words.text.trim_matches('\n').to_owned(), look))
    }
}

/// Whether an element has the place of the page's number.
fn is_paging(e: ElementRef) -> bool {
    let here = |e: ElementRef| e.value().name() == "span" && (is(e, "page") || is(e, "topage"));
    here(e) || children(e).any(is_paging)
}

/// The texts of a line and the numbers in it.
fn paging(e: ElementRef) -> Vec<Token> {
    fn walk(e: ElementRef, text: &mut String, out: &mut Vec<Token>) {
        for node in e.children() {
            if let Node::Text(t) = node.value() {
                text.push_str(t);
            }
            let Some(child) = ElementRef::wrap(node) else {
                continue;
            };
            let number = match () {
                () if child.value().name() != "span" => None,
                () if is(child, "page") => Some(Token::PageNumber),
                () if is(child, "topage") => Some(Token::PageCount),
                () => None,
            };
            if let Some(number) = number {
                push(text, out);
                out.push(number);
            } else {
                walk(child, text, out);
            }
        }
    }
    fn push(text: &mut String, out: &mut Vec<Token>) {
        let said = std::mem::take(text);
        let mut line = said.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            return;
        }
        if !out.is_empty() && said.starts_with(|c: char| c.is_ascii_whitespace()) {
            line.insert(0, ' ');
        }
        if said.ends_with(|c: char| c.is_ascii_whitespace()) {
            line.push(' ');
        }
        out.push(Token::Text(line));
    }
    let (mut text, mut out) = (String::new(), Vec::new());
    walk(e, &mut text, &mut out);
    push(&mut text, &mut out);
    out
}

/// Whether an element is not printed: a script, or what a style hides.
fn hidden(e: ElementRef) -> bool {
    let shown_wide = is(e, "d-md-table-cell");
    matches!(
        e.value().name(),
        "script" | "style" | "head" | "title" | "template"
    ) || is(e, "d-none") && !shown_wide
        || is(e, "d-md-none")
}

fn words(e: ElementRef, look: &Look, out: &mut Words) {
    for node in e.children() {
        match node.value() {
            Node::Text(text) => out.add(text, look),
            Node::Element(_) => {
                let Some(e) = ElementRef::wrap(node).filter(|e| !hidden(*e)) else {
                    continue;
                };
                if e.value().name() == "br" {
                    out.broken();
                    continue;
                }
                let apart = is_block(e);
                if apart && !out.text.is_empty() && !out.text.ends_with('\n') {
                    out.broken();
                }
                words(e, &look.inside(e), out);
                if apart && !out.text.is_empty() && !out.text.ends_with('\n') {
                    out.broken();
                }
            }
            _ => {}
        }
    }
}

fn percent(v: f64) -> u8 {
    v.round().clamp(0.0, TILE - 1.0) as u8
}

impl Reader {
    fn lay(&mut self, piece: Piece, (from, to): (u8, u8)) {
        let above = std::mem::take(&mut self.due);
        self.laid.push(Laid {
            piece,
            from,
            to,
            above,
        });
    }

    fn say(&mut self, words: &mut Words, at: (u8, u8)) {
        if let Some((text, look)) = words.taken().filter(|(text, _)| !text.is_empty()) {
            self.lay(Piece::Text(text, look), at);
        }
    }

    /// What is in an element, one below the other.
    fn flow(&mut self, e: ElementRef, look: &Look, at: (u8, u8)) -> Result<(), String> {
        let mut line = Words::default();
        for node in e.children() {
            if let Node::Text(text) = node.value() {
                line.add(text, look);
            }
            let Some(child) = ElementRef::wrap(node).filter(|e| !hidden(*e)) else {
                continue;
            };
            let own = look.inside(child);
            if child.value().name() == "br" {
                line.broken();
            } else if is_block(child) {
                self.say(&mut line, at);
                self.block(child, &own, at)?;
            } else {
                words(child, &own, &mut line);
            }
        }
        self.say(&mut line, at);
        Ok(())
    }

    fn block(&mut self, e: ElementRef, look: &Look, at: (u8, u8)) -> Result<(), String> {
        if self.letter && e.value().id() == Some("informations") {
            // The block beside the address says the same.
            return Ok(());
        }
        if is_paging(e) && !children(e).any(|c| is_block(c) && is_paging(c)) {
            self.paging = Some((paging(e), look.clone()));
            return Ok(());
        }
        let of_letter = |e: ElementRef| {
            let around = e.parent().and_then(ElementRef::wrap);
            around.is_some_and(|around| is(around, "invoice_note"))
        };
        let unseen = is(e, "pt-5") && !is(e, "page") && of_letter(e);
        if self.letter && (is(e, "din_company_info") || unseen) {
            // Its parts stand in their places, and what Odoo's styles hide.
            return Ok(());
        }
        self.due = self.due.max(space(e, 't'));
        if self.letter && is(e, "o_main_table") {
            self.due = self.due.max(8.46);
        }
        let (from, to) = (f64::from(at.0), f64::from(at.1) + 1.0);
        match e.value().name() {
            "table" => self.table(e, look, at)?,
            "img" => self.picture(e, at)?,
            "hr" => {
                if !is(e, "border-0") {
                    let ruled = Look {
                        rules: (true, false),
                        size: 10,
                        ..Look::PLAIN
                    };
                    self.lay(Piece::Text(String::new(), ruled), at);
                }
            }
            _ if is(e, "row") => self.row(e, look, at)?,
            _ if is(e, "d-flex") && children(e).filter(|c| !hidden(*c)).count() > 1 => {
                self.beside(e, look, at)?;
            }
            // Bootstrap's grid also stands outside a row, where a part floats.
            _ if is(e, "float-end") => {
                let part = twelfths(e, "col-").unwrap_or(6.0) / 12.0;
                let own = (percent(to - (to - from) * part), at.1);
                self.flow(e, look, own)?;
            }
            _ => self.flow(e, look, at)?,
        }
        self.due = self.due.max(space(e, 'b'));
        Ok(())
    }

    /// The columns of a row, by Bootstrap's classes. More than twelve go on below.
    fn row(&mut self, e: ElementRef, look: &Look, at: (u8, u8)) -> Result<(), String> {
        let columns: Vec<_> = children(e).filter(|c| !hidden(*c)).collect();
        let whole = f64::from(at.1) + 1.0 - f64::from(at.0);
        let said = |c: &ElementRef| twelfths(*c, "col-").map(|n| n / 12.0 * whole);
        let offset = |c: &ElementRef| twelfths(*c, "offset-").unwrap_or(0.0) / 12.0 * whole;
        let least = |c: &ElementRef| said(c).unwrap_or(1.0) + offset(c);
        let mut lines: Vec<(Vec<ElementRef>, f64)> = Vec::new();
        for c in columns {
            let wide = least(&c);
            match lines.last_mut() {
                Some((line, taken)) if *taken + wide <= whole + 0.5 => {
                    line.push(c);
                    *taken += wide;
                }
                _ => lines.push((vec![c], wide)),
            }
        }
        for (line, _) in lines {
            let taken: f64 = line
                .iter()
                .map(|c| said(c).unwrap_or(0.0) + offset(c))
                .sum();
            let open = line.iter().filter(|c| said(c).is_none()).count().max(1);
            let each = ((whole - taken) / open as f64).max(1.0);
            let mut parts = Vec::new();
            let mut from = f64::from(at.0);
            for c in line {
                from += offset(&c);
                if is(c, "ms-auto") {
                    // It stands at the end; a table in it knows how wide it is.
                    from = from.max(f64::from(at.1) + 1.0 - said(&c).unwrap_or(each));
                }
                let to = from + said(&c).unwrap_or(each);
                let end = percent(to - 1.0).min(at.1);
                parts.push((c, (percent(from).min(end), end)));
                from = to;
            }
            self.columns(parts, look)?;
        }
        Ok(())
    }

    /// Two things on one line, the last at its end.
    fn beside(&mut self, e: ElementRef, look: &Look, at: (u8, u8)) -> Result<(), String> {
        let parts: Vec<_> = children(e).filter(|c| !hidden(*c)).collect();
        let whole = f64::from(at.1) + 1.0 - f64::from(at.0);
        let each = whole / parts.len() as f64;
        let place = |i: usize| {
            let from = f64::from(at.0) + each * i as f64;
            (percent(from), percent(from + each - 1.0).min(at.1))
        };
        let parts = parts.into_iter().enumerate();
        self.columns(parts.map(|(i, c)| (c, place(i))).collect(), look)
    }

    /// Parts side by side. Where each is but texts they are the rows of a table,
    /// so that the first of each stand on one line.
    fn columns(&mut self, parts: Vec<(ElementRef, (u8, u8))>, look: &Look) -> Result<(), String> {
        let due = std::mem::take(&mut self.due);
        let before = std::mem::take(&mut self.laid);
        let mut each = Vec::new();
        for (e, at) in parts {
            self.block(e, &look.inside(e), at)?;
            self.due = 0.0;
            let laid = std::mem::take(&mut self.laid);
            if !laid.is_empty() {
                each.push((laid, at));
            }
        }
        self.laid = before;
        self.due = due;
        let only_texts = |laid: &[Laid]| laid.iter().all(|l| matches!(l.piece, Piece::Text(..)));
        if each.len() < 2 || !each.iter().all(|(laid, _)| only_texts(laid)) {
            for (laid, _) in each {
                for mut l in laid {
                    l.above = l.above.max(std::mem::take(&mut self.due));
                    self.laid.push(l);
                }
            }
            return Ok(());
        }
        let most = each.iter().map(|(laid, _)| laid.len()).max().unwrap_or(0);
        let cell = |row: usize, (laid, at): &(Vec<Laid>, (u8, u8))| {
            let Some(Laid {
                piece: Piece::Text(text, look),
                ..
            }) = laid.get(row)
            else {
                return None;
            };
            Some(Cell {
                text: text.clone(),
                look: look.clone(),
                from: at.0,
                to: at.1,
            })
        };
        let rows = (0..most).map(|row| each.iter().filter_map(|part| cell(row, part)).collect());
        let at = (each[0].1 .0, each[each.len() - 1].1 .1);
        let rows = rows.collect();
        let header = false;
        self.lay(Piece::Table { rows, header }, at);
        Ok(())
    }

    fn picture(&mut self, e: ElementRef, at: (u8, u8)) -> Result<(), String> {
        let from = e.value().attr("src").unwrap_or_default();
        let Some((_, data)) = from
            .strip_prefix("data:image/")
            .and_then(|d| d.split_once(";base64,"))
        else {
            // Odoo's own mark in the middle of a code to scan is such a file.
            return if from.starts_with("/account/static/") {
                Ok(())
            } else {
                Err("a picture that is not in the document".into())
            };
        };
        let bytes = decoded(data).ok_or("a picture that cannot be read")?;
        let key = format!("picture {}", self.pictures.len() + 1);
        self.pictures.insert(key.clone(), bytes);
        let height = if is(e, "o_company_logo_small") {
            12.0
        } else {
            28.0
        };
        self.lay(Piece::Picture(key, height), at);
        Ok(())
    }

    /// A table. Its columns are as wide as what is in them, and what is left over
    /// or missing is the widest one's.
    fn table(&mut self, table: ElementRef, look: &Look, at: (u8, u8)) -> Result<(), String> {
        let mut rows = Vec::new();
        let mut heads = 0;
        collect_rows(table, &look.inside(table), &mut |tr, head, look| {
            heads += usize::from(head);
            rows.push((tr, look.clone()));
        });
        let is_cell = |e: &ElementRef| matches!(e.value().name(), "td" | "th") && !hidden(*e);
        // What only places things has pictures and blocks in its cells.
        let of_blocks = |tr: &ElementRef| {
            children(*tr).filter(is_cell).any(|cell| {
                cell.descendants()
                    .filter_map(ElementRef::wrap)
                    .any(|e| matches!(e.value().name(), "img" | "table" | "ul"))
            })
        };
        if rows.iter().any(|(tr, _)| of_blocks(tr)) {
            for (tr, look) in rows {
                let cells: Vec<_> = children(tr).filter(is_cell).collect();
                let spans: Vec<f64> = cells.iter().map(|c| span(*c) as f64).collect();
                let whole = f64::from(at.1) + 1.0 - f64::from(at.0);
                let each = whole / spans.iter().sum::<f64>().max(1.0);
                let place = |i: usize| {
                    let from = f64::from(at.0) + each * spans[..i].iter().sum::<f64>();
                    let to = from + each * spans[i];
                    (percent(from), percent(to - 1.0).min(at.1))
                };
                let parts = cells.into_iter().enumerate();
                self.columns(parts.map(|(i, c)| (c, place(i))).collect(), &look)?;
            }
            return Ok(());
        }
        // Each cell with the columns it has.
        let mut found: Vec<Vec<Held>> = Vec::new();
        for (tr, look) in &rows {
            let mut from = 0;
            let mut cells = Vec::new();
            for cell in children(*tr).filter(is_cell) {
                let mut own = look.inside(cell);
                let mut said = Words::default();
                words(cell, &own, &mut said);
                let span = span(cell);
                let (text, shown) = said.taken().unwrap_or((String::new(), own.clone()));
                own = Look {
                    align: own.align,
                    ..shown
                };
                cells.push(Held {
                    text,
                    look: own,
                    from,
                    span,
                });
                from += span;
            }
            found.push(cells);
        }
        let all = |of: &dyn Fn(&Held) -> Option<usize>| found.iter().flatten().filter_map(of).max();
        // What has all of them has as many as the others.
        let ends = |c: &Held| c.from + if c.span == ALL { 1 } else { c.span };
        let count = all(&|c| Some(ends(c))).unwrap_or(0);
        if count == 0 {
            return Ok(());
        }
        let pad = 2.0 * 2.0 * POINT / self.page * TILE + 1.5;
        // A column that only merged cells have is there for those that have no other.
        let mut widths = vec![0.0f64; count];
        let wide = |text: &str, look: &Look| {
            let lines = text.split('\n').map(|line| look.width(line, self.page));
            lines.fold(1.0, f64::max) + pad
        };
        for Held {
            text,
            look,
            from,
            span,
        } in found.iter().flatten()
        {
            if *span == 1 {
                widths[*from] = widths[*from].max(wide(text, look));
            }
        }
        let single = widths.clone();
        for c in found.iter().flatten().filter(|c| c.span > 1) {
            let own = c.from..(c.from + c.span).min(count);
            if !c.text.is_empty() && single[own.clone()].iter().all(|w| *w == 0.0) {
                let there: f64 = widths[own.clone()].iter().sum();
                widths[own.end - 1] += (wide(&c.text, &c.look) - there).max(0.0);
            }
        }
        let whole = f64::from(at.1) + 1.0 - f64::from(at.0);
        let totals = is(table, "o_total_table");
        // The block of the letter has a table over its whole width.
        let full = !totals && (is(table, "table") || self.letter);
        let sum: f64 = widths.iter().sum();
        let widest = (0..count).fold(0, |a, b| if widths[b] > widths[a] { b } else { a });
        if sum > whole {
            let others = sum - widths[widest];
            widths[widest] = (whole - others).max(whole / count as f64 / 2.0);
            let over: f64 = widths.iter().sum::<f64>() / whole;
            if over > 1.0 {
                widths.iter_mut().for_each(|w| *w /= over);
            }
        } else if full {
            // The description takes what the numbers leave.
            widths[0] += whole - sum;
        }
        // Totals stand at the end of their part.
        let sum: f64 = widths.iter().sum();
        let mut from = f64::from(at.0);
        if totals {
            widths[0] += whole - sum;
        }
        let mut ends = Vec::with_capacity(count + 1);
        ends.push(from);
        for w in &widths {
            from += w;
            ends.push(from);
        }
        let rows: Vec<Vec<Cell>> = found
            .into_iter()
            .enumerate()
            .map(|(row, cells)| {
                let ruled = |of: ElementRef| is(of, "o_subtotal") || is(of, "o_total");
                let above = totals && ruled(rows[row].0);
                let head = row < heads;
                let cells = cells.into_iter().map(
                    |Held {
                         text,
                         mut look,
                         from: first,
                         span,
                     }| {
                        let after = (first + span).min(count);
                        look.rules = (above, head);
                        Cell {
                            text,
                            look,
                            from: percent(ends[first]),
                            to: percent(ends[after] - 1.0).min(at.1),
                        }
                    },
                );
                cells.collect()
            })
            .collect();
        let rows: Vec<Vec<Cell>> = rows
            .into_iter()
            .filter(|row| row.iter().any(|cell| !cell.text.is_empty()))
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        let place = (percent(ends[0]), percent(ends[count] - 1.0).min(at.1));
        let header = heads == 1;
        self.lay(Piece::Table { rows, header }, place);
        Ok(())
    }
}

/// What a note says that has all columns.
const ALL: usize = 99;

/// How many columns a cell has.
fn span(cell: ElementRef) -> usize {
    let said = cell.value().attr("colspan").and_then(|n| n.parse().ok());
    said.unwrap_or(1).clamp(1, ALL)
}

/// The rows of a table, also of those that a template put a `div` around.
fn collect_rows<'a>(
    e: ElementRef<'a>,
    look: &Look,
    each: &mut dyn FnMut(ElementRef<'a>, bool, &Look),
) {
    for child in children(e).filter(|c| !hidden(*c)) {
        let own = look.inside(child);
        if child.value().name() == "tr" {
            each(child, e.value().name() == "thead", &own);
        } else {
            collect_rows(child, &own, each);
        }
    }
}

/// Base64 to bytes.
pub(crate) fn decoded(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut have) = (0u32, 0);
    for b in text.bytes().filter(|b| !b.is_ascii_whitespace()) {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        bits = bits << 6 | u32::from(v);
        have += 6;
        if have >= 8 {
            have -= 8;
            out.push((bits >> have & 0xff) as u8);
        }
    }
    Some(out)
}

/// What is said to `ogar-doc-ir`: the regions of the page, and how they look.
struct Sheet {
    width: f64,
    height: f64,
    regions: Vec<Region>,
    hints: Vec<RegionLayout>,
    styles: BTreeMap<String, TextStyle>,
    /// The size of each picture in millimetres.
    sizes: BTreeMap<String, (f64, f64)>,
}

impl Sheet {
    fn across(&self, mm: f64) -> u8 {
        percent(mm / self.width * TILE)
    }

    fn down(&self, mm: f64) -> u8 {
        percent(mm / self.height * TILE)
    }

    fn named(&mut self, look: &Look) -> String {
        let name = look.name();
        let style = || look.style();
        self.styles.entry(name.clone()).or_insert_with(style);
        name
    }

    fn region(&mut self, kind: RegionKind, bbox: BBoxRail) -> &mut Region {
        let order = self.regions.len() as u16;
        self.regions.push(Region {
            kind,
            bbox,
            reading_order: order,
            text: None,
            cells: Vec::new(),
            children: Vec::new(),
        });
        let last = self.regions.len() - 1;
        &mut self.regions[last]
    }

    /// The size of a picture in a place so wide and so high.
    fn fitted(&self, key: &str, width: f64, height: f64) -> (f64, f64) {
        let (w, h) = self.sizes[key];
        let times = (width / w).min(height / h).min(1.0);
        (w * times, h * times)
    }

    /// How high a piece is, with its lines broken where they are too long.
    fn high(&self, laid: &Laid) -> f64 {
        let lines = |text: &str, look: &Look, from: u8, to: u8| {
            let whole = f64::from(to) + 1.0 - f64::from(from);
            let line = |line: &str| (look.width(line, self.width) / whole).ceil().max(1.0);
            // The renderer pads a text, and not each of its lines.
            let one = f64::from(look.size) / 10.0 * 1.2 * POINT;
            look.height() + (text.split('\n').map(line).sum::<f64>() - 1.0) * one
        };
        match &laid.piece {
            Piece::Text(text, look) => lines(text, look, laid.from, laid.to),
            Piece::Table { rows, .. } => {
                let cell = |c: &Cell| lines(&c.text, &c.look, c.from, c.to);
                let row = |row: &Vec<Cell>| row.iter().map(cell).fold(0.0, f64::max);
                rows.iter().map(row).sum()
            }
            Piece::Picture(key, height) => {
                let steps = f64::from(laid.to) + 1.0 - f64::from(laid.from);
                self.fitted(key, steps / TILE * self.width, *height).1
            }
        }
    }

    /// Pieces that stand at a place, one below the other from `top`. Gives where
    /// they end. `kind` is a header or a footer, or a text of the first page.
    fn stand(&mut self, pieces: Vec<Laid>, kind: RegionKind, top: f64) -> f64 {
        let mut y = top;
        for (i, laid) in pieces.into_iter().enumerate() {
            y += if i == 0 { 0.0 } else { laid.above };
            let furniture = matches!(kind, RegionKind::Header | RegionKind::Footer);
            if let (true, Piece::Table { rows, .. }) = (furniture, &laid.piece) {
                // A header has no tables: each cell is a text at its place.
                for row in rows {
                    let cell = |cell: &Cell| Laid {
                        piece: Piece::Text(cell.text.clone(), cell.look.clone()),
                        from: cell.from,
                        to: cell.to,
                        above: 0.0,
                    };
                    let cells: Vec<Laid> = row.iter().map(cell).collect();
                    let high = cells.iter().map(|c| self.high(c)).fold(0.0, f64::max);
                    for cell in cells {
                        let place = (kind, self.down(y), self.down(y + high));
                        self.put(cell, Some(place));
                    }
                    y += high;
                }
                continue;
            }
            let high = self.high(&laid);
            let (from, to) = (self.down(y), self.down(y + high).max(self.down(y)));
            y += high;
            self.put(laid, Some((kind, from, to)));
        }
        y
    }

    /// A piece as a region: at its place, or else in the flow.
    fn put(&mut self, laid: Laid, place: Option<(RegionKind, u8, u8)>) {
        // In the flow only the columns count.
        let (kind, top, bottom) = place.unwrap_or((RegionKind::Text, 128, 128));
        let bx = |from: u8, to: u8| BBoxRail {
            tl: Rail { x: from, y: top },
            br: Rail {
                x: to.max(from),
                y: bottom,
            },
        };
        let space = (laid.above * 10.0).round() as u32;
        let space_before = (place.is_none() && space > 0).then_some(Mm10(space));
        let hint = |region: usize| RegionLayout {
            region: region as u16,
            space_before,
            ..RegionLayout::default()
        };
        match laid.piece {
            Piece::Text(text, look) => {
                let style = Some(self.named(&look));
                self.region(kind, bx(laid.from, laid.to)).text = Some(text);
                let hint = hint(self.regions.len() - 1);
                self.hints.push(RegionLayout { style, ..hint });
            }
            Piece::Picture(key, height) => {
                let steps = f64::from(laid.to) + 1.0 - f64::from(laid.from);
                let (w, _) = self.fitted(&key, steps / TILE * self.width, height);
                let to = laid.from.saturating_add(self.across(w));
                let bbox = bx(laid.from, to.min(laid.to));
                let figure = Region {
                    kind: RegionKind::Figure,
                    bbox,
                    reading_order: 0,
                    text: Some(key),
                    cells: Vec::new(),
                    children: Vec::new(),
                };
                self.region(kind, bbox).children = vec![figure];
                let hint = hint(self.regions.len() - 1);
                self.hints.push(hint);
            }
            Piece::Table { rows, header } => {
                // A region addresses its rows by a byte.
                for (part, rows) in rows.chunks(250).enumerate() {
                    let mut cells = Vec::new();
                    let mut looks = Vec::new();
                    for (row, of) in rows.iter().enumerate() {
                        for (col, cell) in of.iter().enumerate() {
                            let (row, col) = (row as u8, col as u8);
                            looks.push(CellLayout {
                                row: Some(row),
                                col: Some(col),
                                style: Some(self.named(&cell.look)),
                                align: None,
                            });
                            cells.push(TableCell {
                                row,
                                col,
                                text: cell.text.clone(),
                                bbox: bx(cell.from, cell.to),
                                confidence: u8::MAX,
                            });
                        }
                    }
                    let whole = bx(laid.from, laid.to);
                    self.region(RegionKind::Table, whole).cells = cells;
                    let hint = hint(self.regions.len() - 1);
                    self.hints.push(RegionLayout {
                        header_row: header && part == 0,
                        continues: part > 0,
                        cells: looks,
                        ..hint
                    });
                }
            }
        }
    }
}

/// The first element of the class below `e`.
fn first<'a>(e: ElementRef<'a>, class: &str) -> Option<ElementRef<'a>> {
    let of = e.descendants().filter_map(ElementRef::wrap);
    of.into_iter().find(|e| is(*e, class))
}

/// A document as a page of `ogar-doc-ir`, with all that says how it looks.
struct Observed {
    page: DocIr,
    map: AreaMap,
    theme: DocTheme,
    hints: Vec<RegionLayout>,
    /// Each picture by its key, with its size in millimetres.
    pictures: BTreeMap<String, (Vec<u8>, (f64, f64))>,
}

fn tenths(mm: f64) -> Mm10 {
    Mm10((mm * 10.0).round() as u32)
}

/// The PDF of a document that Odoo rendered for `report_type` "pdf".
///
/// # Errors
///
/// What of the document cannot be printed: another layout, a picture that is not
/// in it, or a letter that the font does not have.
pub fn pdf(html: &str, paper: &Paper) -> Result<Vec<u8>, String> {
    pdf_with(html, paper, Vec::new(), None)
}

/// The same with files in it, and written as PDF/A.
///
/// # Errors
///
/// As [`pdf`].
pub(crate) fn pdf_with(
    html: &str,
    paper: &Paper,
    files: Vec<Attachment>,
    pdfa: Option<PdfA>,
) -> Result<Vec<u8>, String> {
    let seen = observed(html, paper)?;
    let assets = |key: &str| {
        let (bytes, (width, height)) = seen.pictures.get(key)?;
        Some(BrandAsset {
            bytes,
            width: tenths(*width),
            height: tenths(*height),
        })
    };
    page_to_pdf(
        &mut files
            .into_iter()
            .fold(ferroreport::Renderer::new().pdfa(pdfa), |r, f| r.attach(f)),
        &seen.page,
        &seen.map,
        &seen.theme,
        &seen.hints,
        &assets,
        ferroreport::Value::Null,
    )
    .map_err(|e| e.to_string())
}

fn observed(html: &str, paper: &Paper) -> Result<Observed, String> {
    let document = Html::parse_document(html);
    let root = document.root_element();
    let part = |class: &str| first(root, class).ok_or(format!("a document without {class}"));
    let (header, article, footer) = (part("header")?, part("article")?, part("footer")?);
    let letter = is(article, "invoice_note") && first(article, "din_company_info").is_some();

    let (width, height) = (paper.width, paper.height);
    // The letter's styles go in by 5 mm and 10 mm. Odoo's other layouts have no
    // margin on paper but that of their container.
    let (left, right) = if letter {
        (paper.left + 5.0, paper.right + 10.0)
    } else {
        (paper.left.max(15.0), paper.right.max(15.0))
    };
    let mut sheet = Sheet {
        width,
        height,
        regions: Vec::new(),
        hints: Vec::new(),
        styles: BTreeMap::new(),
        sizes: BTreeMap::new(),
    };
    let across = |mm: f64| mm / width * TILE;
    let at = |from: f64, to: f64| {
        (
            percent(across(from).ceil()),
            percent(across(to).floor() - 1.0),
        )
    };
    let text = at(left, width - right);
    let mut reader = Reader {
        page: width,
        laid: Vec::new(),
        pictures: BTreeMap::new(),
        due: 0.0,
        letter,
        paging: None,
    };
    let mut read = |e: ElementRef, at: (u8, u8)| {
        reader.due = 0.0;
        let mut look = Look::PLAIN.inside(e);
        // What Odoo's styles of the letter say of its parts.
        for (part, times) in [("address", 0.8), ("footer", 0.62)] {
            if letter && is(e, part) {
                look.size = (f64::from(look.size) * times) as u16;
            }
        }
        reader.flow(e, &look, at)?;
        Ok::<_, String>(std::mem::take(&mut reader.laid))
    };
    let head = read(header, text)?;
    let foot = read(footer, text)?;
    // The window of the envelope is 85 mm wide, and the block beside it 75 mm.
    let window = first(article, "address").filter(|_| letter);
    let window = window.map(|e| read(e, at(left, left + 80.0))).transpose()?;
    let beside = first(article, "information_block").filter(|_| letter);
    let beside = beside
        .map(|e| read(e, at(118.0, width - right)))
        .transpose()?;
    let body = read(article, text)?;

    let laid = [
        Some(&head),
        Some(&foot),
        window.as_ref(),
        beside.as_ref(),
        Some(&body),
    ];
    let pieces = laid.into_iter().flatten().flatten().map(|laid| &laid.piece);
    let numbered = reader.paging.iter().find_map(|(tokens, look)| {
        tokens.iter().find_map(|token| match token {
            Token::Text(text) => look.unknown(text),
            _ => None,
        })
    });
    let refused = |letter: char| format!("the letter {letter}, which its font does not have");
    if let Some(letter) = numbered {
        return Err(refused(letter));
    }
    for piece in pieces {
        if matches!(piece, Piece::Table { rows, .. } if rows.iter().any(|r| r.len() > 255)) {
            return Err("a table with more than 255 columns".into());
        }
        let unknown = match piece {
            Piece::Text(text, look) => look.unknown(text),
            Piece::Table { rows, .. } => {
                let mut cells = rows.iter().flatten();
                cells.find_map(|cell| cell.look.unknown(&cell.text))
            }
            Piece::Picture(..) => None,
        };
        if let Some(letter) = unknown {
            return Err(refused(letter));
        }
    }

    for (key, bytes) in &reader.pictures {
        let size = imagesize::blob_size(bytes).map_err(|e| format!("a picture: {e}"))?;
        // As a browser has it, 96 of its points to an inch.
        let mm = |n: usize| (n as f64 / 96.0 * 25.4).max(1.0);
        let size = (mm(size.width), mm(size.height));
        sheet.sizes.insert(key.clone(), size);
    }

    let below = sheet.stand(head, RegionKind::Header, 8.0);
    let mut map = AreaMap {
        version: area::DOC_AREA_MAP_VERSION.into(),
        name: "odoo".into(),
        readings: Vec::new(),
    };
    if letter {
        map = area::area_map_from_json(area::DIN5008_LETTER_B_JSON).map_err(|e| e.to_string())?;
        let one = |meaning: &str| meaning == "recipient_address" || meaning == "reference_block";
        map.readings.retain(|r| one(&r.meaning));
        let ends = [
            sheet.stand(window.unwrap_or_default(), RegionKind::Text, 45.0),
            sheet.stand(beside.unwrap_or_default(), RegionKind::Text, 50.0),
        ];
        // A long address still is one, and stays above what flows.
        let end = sheet.down(ends[0].max(ends[1])).min(127);
        for reading in &mut map.readings {
            reading.window.br.y = reading.window.br.y.max(end);
        }
    }
    let mut footer_style = Look::PLAIN;
    let tokens = reader.paging.take().map(|(tokens, look)| {
        footer_style = look;
        PageFurniture { tokens }
    });
    let edge = height - paper.bottom;
    let numbered = tokens.as_ref().map_or(0.0, |_| footer_style.height());
    sheet.stand(foot, RegionKind::Footer, edge + numbered);
    for laid in body {
        sheet.put(laid, None);
    }

    let page_footer = Some(sheet.named(&footer_style));
    let body = Some(sheet.named(&Look::PLAIN));
    let theme = DocTheme {
        version: DOC_THEME_VERSION.into(),
        page: PageFormat {
            width: tenths(width.min(height)),
            height: tenths(width.max(height)),
            orientation: if width > height {
                Orientation::Landscape
            } else {
                Orientation::Portrait
            },
            margins: Margins {
                top: tenths(if letter {
                    paper.top
                } else {
                    paper.top.max(below + 4.0)
                }),
                right: tenths(right),
                bottom: tenths(paper.bottom),
                left: tenths(left),
            },
        },
        styles: sheet.styles.into_values().collect(),
        roles: StyleRoles {
            body,
            page_footer,
            ..StyleRoles::default()
        },
        header: None,
        footer: tokens,
    };
    let page = DocIr {
        version: DOC_IR_VERSION.into(),
        source: Provenance::Dom,
        geometry: Geometry::DomOrder,
        content_sha256: Sha256::digest(html.as_bytes()).into(),
        mime: "text/html".into(),
        pages: vec![DocPage {
            number: 0,
            width: width.round() as u32,
            height: height.round() as u32,
            regions: sheet.regions,
        }],
        fields: Vec::new(),
    };
    let sizes = sheet.sizes;
    let sized = |(key, bytes): (String, Vec<u8>)| {
        let size = sizes[&key];
        (key, (bytes, size))
    };
    Ok(Observed {
        page,
        map,
        theme,
        hints: sheet.hints,
        pictures: reader.pictures.into_iter().map(sized).collect(),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const A4: Paper = Paper {
        width: 210.0,
        height: 297.0,
        top: 45.0,
        right: 10.0,
        bottom: 40.0,
        left: 20.0,
    };
    /// One black point.
    const DOT: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAAAAAA6fptVAAAACklEQVR4nGNgAAAAAgABSK+kcQAAAABJRU5ErkJggg==";

    /// A letter as Odoo's template makes one, with these rows of its table.
    pub(crate) fn letter(rows: &str) -> String {
        format!(
            r#"<html><head><title>Not said</title></head><body><main>
<div class="header din_page"><table class="company_header"><tr><td></td>
  <td><img src="data:image/png;base64,{DOT}"/></td></tr></table></div>
<div class="din_page invoice_note article">
  <table class="din_company_info"><tr>
    <td><div class="address"><div class="colored_address"><span>Us</span>
      <span>|</span> <span>Here 1</span></div><hr/>
      <address><div>You</div><div>There 2<br/>Town</div></address></div></td>
    <td><div class="information_block"><table><tr><td>Number</td><td>N 1</td></tr></table></div></td>
  </tr></table>
  <h2><span> Invoice </span></h2>
  <div class="page">
    <div id="informations" class="row"><div class="col"><strong>Number again</strong></div></div>
    <table class="table o_main_table"><thead><tr><th>What</th><th class="text-end">Sum</th></tr></thead>
      <tbody>{rows}</tbody></table>
    <div class="row"><div class="col-6"><strong>Left</strong><div>below</div></div>
      <div class="col-6"><strong>Right</strong></div></div>
    <p>All of it <b>is</b> said.</p><p class="d-none">Hidden</p>
  </div></div>
<div class="din_page footer"><div class="text-end">Page: <span class="page"></span> of
  <span class="topage"></span></div><div>Bank</div></div>
</main></body></html>"#
        )
    }

    const ROW: &str = r#"<tr><td>Ware</td><td class="text-end">1 €</td></tr>"#;

    fn texts(region: &Region) -> Vec<&str> {
        let cells = region.cells.iter().map(|cell| &*cell.text);
        let own = region.text.as_deref().into_iter().chain(cells);
        own.chain(region.children.iter().flat_map(texts)).collect()
    }

    fn all(seen: &Observed) -> Vec<&str> {
        seen.page.pages[0].regions.iter().flat_map(texts).collect()
    }

    fn region<'a>(seen: &'a Observed, text: &str) -> (usize, &'a Region) {
        let mut all = seen.page.pages[0].regions.iter().enumerate();
        all.find(|(_, r)| texts(r).contains(&text)).expect(text)
    }

    #[test]
    fn a_letter_is_said_whole_and_once() {
        let seen = observed(&letter(ROW), &A4).unwrap();
        let expected = [
            "picture 1",
            "Us | Here 1",
            "",
            "You",
            "There 2\nTown",
            "Number",
            "N 1",
            "Bank",
            "Invoice",
            "What",
            "Sum",
            "Ware",
            "1 €",
            "Left",
            "Right",
            "below",
            "All of it is said.",
        ];
        assert_eq!(all(&seen), expected);
        let page = |t: &str| Token::Text(t.into());
        let tokens = &seen.theme.footer.as_ref().unwrap().tokens;
        let number = [
            page("Page: "),
            Token::PageNumber,
            page(" of "),
            Token::PageCount,
        ];
        assert_eq!(tokens[..], number);
    }

    #[test]
    fn the_address_stands_in_its_window_and_the_rest_flows() {
        let seen = observed(&letter(ROW), &A4).unwrap();
        let meaning = |text: &str| {
            let reading = seen.map.reading_for(region(&seen, text).1);
            reading.map(|r| &*r.meaning)
        };
        assert_eq!(meaning("You"), Some("recipient_address"));
        assert_eq!(meaning("N 1"), Some("reference_block"));
        assert_eq!(meaning("Invoice"), None);
        assert_eq!(region(&seen, "Bank").1.kind, RegionKind::Footer);
        // 45 mm from the top, and 25 mm from the side.
        let top = seen.page.pages[0].regions[1].bbox.tl;
        assert_eq!((top.x, top.y), (31, 39));
    }

    #[test]
    fn a_table_has_its_header_and_its_numbers_at_the_end() {
        let seen = observed(&letter(ROW), &A4).unwrap();
        let (at, table) = region(&seen, "Ware");
        let hint = seen
            .hints
            .iter()
            .find(|h| usize::from(h.region) == at)
            .unwrap();
        assert!(hint.header_row && !hint.continues);
        let last = |c: &&CellLayout| c.col == Some(1);
        let styles = hint
            .cells
            .iter()
            .filter(last)
            .map(|c| c.style.clone().unwrap());
        assert!(styles.clone().all(|s| s.ends_with("-right")), "{styles:?}");
        // The number takes what it needs, and the text the rest.
        let width = |c: &TableCell| c.bbox.br.x - c.bbox.tl.x;
        assert!(width(&table.cells[0]) > 5 * width(&table.cells[1]));
    }

    #[test]
    fn a_long_table_goes_on() {
        let seen = observed(&letter(&ROW.repeat(600)), &A4).unwrap();
        let tables = seen.page.pages[0].regions.iter().enumerate();
        let of_ware = tables.filter(|(_, r)| texts(r).contains(&"Ware"));
        let parts: Vec<_> = of_ware
            .map(|(at, r)| {
                let hint = seen
                    .hints
                    .iter()
                    .find(|h| usize::from(h.region) == at)
                    .unwrap();
                let ware = texts(r).iter().filter(|t| **t == "Ware").count();
                (ware, hint.header_row, hint.continues)
            })
            .collect();
        assert_eq!(
            parts,
            [(249, true, false), (250, false, true), (101, false, true)]
        );
        assert!(pdf(&letter(&ROW.repeat(600)), &A4)
            .unwrap()
            .starts_with(b"%PDF"));
    }

    /// The document with this as what is said below.
    fn noted(html: &str) -> Observed {
        let said = letter(ROW).replace("<p>All", &format!("{html}<p>All"));
        observed(&said, &A4).unwrap()
    }

    #[test]
    fn a_note_is_said_whole() {
        let seen = noted(r#"<div class="pt-5">Nested</div>"#);
        region(&seen, "Nested");
        // Odoo's styles hide only what stands in the letter itself.
        let hidden = letter(ROW).replace("<h2>", r#"<div class="pt-5">Hidden</div><h2>"#);
        assert!(!all(&observed(&hidden, &A4).unwrap()).contains(&"Hidden"));
    }

    #[test]
    fn columns_that_have_no_room_go_on_below() {
        let row = r#"<div class="row"><div class="col-8">A</div><div class="col-6">B</div>
            <div class="col-6">C</div><div class="col-12">D</div><div class="col">E</div></div>"#;
        let seen = noted(row);
        let at = |text: &str| region(&seen, text).0;
        assert!(at("A") < at("B") && at("B") == at("C"));
        assert!(at("C") < at("D") && at("D") < at("E"));
        let wide = |text: &str| {
            let of = region(&seen, text).1.bbox;
            of.br.x - of.tl.x
        };
        assert_eq!(wide("D"), wide("E"));
    }

    #[test]
    fn a_merged_cell_at_the_end_is_said() {
        let seen = noted(
            r#"<table><tr><td>Label</td><td colspan="2">The value</td></tr>
            <tr><td colspan="4000000000">All of it</td></tr></table>"#,
        );
        let cells = &region(&seen, "The value").1.cells;
        let of = |i: usize| (&*cells[i].text, cells[i].bbox.tl.x, cells[i].bbox.br.x);
        let (label, value, note) = (of(0), of(1), of(2));
        assert_eq!(
            (label.0, value.0, note.0),
            ("Label", "The value", "All of it")
        );
        assert!(label.2 < value.1 && value.2 - value.1 > 10);
        assert_eq!((note.1, note.2), (label.1, value.2));
    }

    #[test]
    fn what_cannot_be_printed_is_said() {
        let refused = |html: String| pdf(&html, &A4).unwrap_err();
        assert_eq!(
            refused(letter(&ROW.replace("Ware", "漢"))),
            "the letter 漢, which its font does not have"
        );
        assert_eq!(
            refused(letter(ROW).replace("Page: ", "頁: ")),
            "the letter 頁, which its font does not have"
        );
        assert_eq!(
            refused(letter(&format!("<tr>{}</tr>", "<td>x</td>".repeat(300)))),
            "a table with more than 255 columns"
        );
        assert_eq!(
            refused(letter(ROW).replace("data:image/png;base64,", "/web/image/")),
            "a picture that is not in the document"
        );
        assert_eq!(
            refused(letter(ROW).replace("header din_page", "din_page")),
            "a document without header"
        );
    }
}
