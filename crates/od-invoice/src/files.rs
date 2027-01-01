//! The files of a move: its PDF, which Odoo has `wkhtmltopdf` make and which
//! [`print`] makes here, what Odoo puts into that, and where all of them are kept.

use std::rc::Rc;

use ferroreport::pdf::{Attachment, PdfA};
use lopdf::{Document, Object, Stream};
use od_orm::Store;
use ruff_python_polyfill::{iter, ops, Args, Ctx, Exc, Records, Value, R};
use scraper::{Html, Selector};
use sha1::{Digest, Sha1};

use crate::host::given;
use crate::print::{self, Paper};
use crate::server;

/// The note, by a PDF that was made in this session, of what it was made from.
const MADE: &str = "a PDF";

fn bytes<'a>(args: &'a Args, at: usize, name: &str) -> R<&'a [u8]> {
    match given(args, at, name) {
        Some(Value::Bytes(bytes)) => Ok(bytes),
        other => Err(Exc::not_lowered(format!("{name} that is {other:?}"))),
    }
}

fn text<'a>(args: &'a Args, at: usize, name: &str) -> R<&'a str> {
    match given(args, at, name) {
        Some(Value::Str(text)) => Ok(text),
        other => Err(Exc::not_lowered(format!("{name} that is {other:?}"))),
    }
}

/// What Odoo's `report.paperformat` says.
pub(crate) fn paper(ctx: &Ctx, format: &Value) -> R<Paper> {
    let mm = |field: &'static str| match ops::attr(ctx, format, field)? {
        Value::Int(n) => Ok(n as f64),
        Value::Float(n) => Ok(n),
        other => Err(Exc::type_error(format!("{field} is {other:?}"))),
    };
    Ok(Paper {
        width: mm("print_page_width")?,
        height: mm("print_page_height")?,
        top: mm("margin_top")?,
        right: mm("margin_right")?,
        bottom: mm("margin_bottom")?,
        left: mm("margin_left")?,
    })
}

/// `ir.actions.report._prepare_html(html, report_model)`: the bodies, whose they are,
/// the header, the footer and what the document says of its paper. The document is not
/// taken apart: [`printed`] finds its parts.
pub(crate) fn whole(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let html = given(&args, 0, "html").cloned().unwrap_or(Value::None);
    let said = match &html {
        Value::Bytes(html) => String::from_utf8_lossy(html).into_owned(),
        html => ruff_python_polyfill::format::str(html),
    };
    let model = given(&args, 1, "report_model").map(ruff_python_polyfill::format::str);
    let articles = Selector::parse(".article").map_err(|e| Exc::not_lowered(e.to_string()))?;
    let document = Html::parse_document(&said);
    let of = |article: scraper::ElementRef| {
        let of = |name: &str| article.value().attr(name);
        let ours = of("data-oe-model").is_some() && of("data-oe-model") == model.as_deref();
        let id = of("data-oe-id").filter(|_| ours);
        id.and_then(|id| id.parse().ok())
            .map_or(Value::None, Value::Int)
    };
    let ids = document.select(&articles).map(of).collect();
    let nothing = ruff_python_polyfill::Dict::default();
    Ok(Value::tuple(vec![
        Value::list(vec![Value::str(said)]),
        Value::list(ids),
        Value::None,
        Value::None,
        Value::dict(nothing),
    ]))
}

/// A number for a PDF, by which what it was made from is noted.
fn number(pdf: &[u8]) -> i64 {
    let sum = Sha1::digest(pdf);
    let mut first = [0; 8];
    first.copy_from_slice(&sum[..8]);
    i64::from_le_bytes(first)
}

/// Note what a PDF is made from: the document, its paper and the names of its files.
fn made(store: &Store, pdf: Vec<u8>, html: Value, sides: Value, names: Vec<Value>) -> Value {
    let from = Value::tuple(vec![html, sides, Value::list(names)]);
    store.note(MADE, number(&pdf), from);
    Value::Bytes(pdf.into())
}

/// `ir.actions.report._run_wkhtmltopdf(bodies, report_ref, ...)`.
pub(crate) fn printed(store: &Store, ctx: &Ctx, reports: &Records, args: Args) -> R {
    let bodies = given(&args, 0, "bodies").ok_or_else(|| Exc::type_error("no bodies"))?;
    let bodies = iter(bodies)?.collect()?;
    let [Value::Str(html)] = &bodies[..] else {
        return Err(Exc::not_lowered("a PDF that is not of one document"));
    };
    if given(&args, 4, "landscape").is_some_and(Value::truthy) {
        return Err(Exc::not_lowered("a document on its side"));
    }
    let reports = Value::Records(Rc::new(reports.clone()));
    let report = match given(&args, 1, "report_ref") {
        Some(of) if of.truthy() => {
            ops::call_method(ctx, &reports, "_get_report", Args::new().pos(of.clone()))?
        }
        _ => reports,
    };
    let format = ops::call_method(ctx, &report, "get_paperformat", Args::new())?;
    let paper = paper(ctx, &format)?;
    let pdf = print::pdf(html, &paper).map_err(Exc::not_lowered)?;
    let sides = [
        paper.width,
        paper.height,
        paper.top,
        paper.right,
        paper.bottom,
        paper.left,
    ];
    let sides = Value::tuple(sides.map(Value::Float).to_vec());
    Ok(made(
        store,
        pdf,
        Value::Str(Rc::clone(html)),
        sides,
        Vec::new(),
    ))
}

fn broken(e: impl std::fmt::Display) -> Exc {
    Exc::not_lowered(format!("a PDF that cannot be read: {e}"))
}

/// Say of a PDF what is written here, as XMP.
fn told(pdf: &[u8], said: &[u8]) -> R<Vec<u8>> {
    let mut document = Document::load_mem(pdf).map_err(broken)?;
    let catalog = document.catalog().map_err(broken)?;
    let at = catalog.get(b"Metadata").and_then(Object::as_reference);
    let said = [
        "<?xpacket begin=\"\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>".as_bytes(),
        said,
        b"<?xpacket end=\"w\"?>",
    ];
    let mut kind = lopdf::Dictionary::new();
    kind.set("Type", "Metadata");
    kind.set("Subtype", "XML");
    let stream = Stream::new(kind, said.concat()).with_compression(false);
    document.set_object(at.map_err(broken)?, stream);
    let mut out = Vec::new();
    document.save_to(&mut out).map_err(broken)?;
    Ok(out)
}

/// `odoo_rs.pdf_with(content, files, pdfa, metadata)`: a PDF of this session with these
/// files in it.
pub(crate) fn with(store: &Store, _: &Ctx, args: Args) -> R {
    let content = bytes(&args, 0, "content")?;
    let from = store.noted(MADE, number(content));
    let Some(Value::Tuple(from)) = from else {
        return Err(Exc::not_lowered("a file for a PDF that was made before"));
    };
    let (Value::Str(html), Value::Tuple(sides), had) = (&from[0], &from[1], &from[2]) else {
        return Err(Exc::type_error("what a PDF is made from"));
    };
    let side = |at: usize| match sides[at] {
        Value::Float(mm) => mm,
        _ => 0.0,
    };
    let paper = Paper {
        width: side(0),
        height: side(1),
        top: side(2),
        right: side(3),
        bottom: side(4),
        left: side(5),
    };
    if had.truthy() {
        return Err(Exc::not_lowered("more files for a PDF that has some"));
    }
    let mut files = Vec::new();
    let mut names = Vec::new();
    for file in iter(&args.pos[1])?.collect()? {
        let file = iter(&file)?.collect()?;
        let [Value::Str(name), Value::Bytes(data), Value::Str(mime)] = &file[..] else {
            return Err(Exc::not_lowered("a file of another kind for a PDF"));
        };
        names.push(Value::Str(Rc::clone(name)));
        files.push(Attachment {
            name: name.to_string(),
            data: data.to_vec().into(),
            mime: mime.to_string(),
            description: None,
            relationship: "Alternative".to_owned(),
        });
    }
    let said = match args.pos.get(3) {
        Some(Value::Bytes(said)) => Some(said),
        _ => None,
    };
    // What Odoo says of it is level A, for which it must be tagged.
    let pdfa = args.pos.get(2).is_some_and(Value::truthy);
    let pdfa = pdfa.then_some(PdfA {
        part: 3,
        level: 'A',
    });
    let mut pdf = print::pdf_with(html, &paper, files, pdfa).map_err(Exc::not_lowered)?;
    if let Some(said) = said {
        pdf = told(&pdf, said)?;
    }
    Ok(made(store, pdf, from[0].clone(), from[1].clone(), names))
}

/// The names of the files in a PDF.
fn names(pdf: &[u8]) -> R<Vec<String>> {
    let document = Document::load_mem(pdf).map_err(broken)?;
    let name = |object: &Object| {
        let of = object.as_dict().ok()?;
        of.get(b"EF").ok()?;
        let name = of.get(b"UF").or_else(|_| of.get(b"F")).ok()?;
        lopdf::decode_text_string(name).ok()
    };
    Ok(document.objects.values().filter_map(name).collect())
}

/// `odoo_rs.pdf_files(content)`.
pub(crate) fn within(_: &Store, _: &Ctx, args: Args) -> R {
    let names = names(bytes(&args, 0, "content")?)?;
    Ok(Value::list(names.into_iter().map(Value::str).collect()))
}

fn sum(contents: &[u8]) -> String {
    let sum = Sha1::digest(contents);
    sum.iter().map(|b| format!("{b:02x}")).collect()
}

/// `ir.attachment._compute_checksum(bin_data)`.
pub(crate) fn checksum(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let contents = match given(&args, 0, "bin_data") {
        Some(Value::Bytes(contents)) => &**contents,
        Some(other) if other.truthy() => {
            return Err(Exc::type_error(format!("the sum of {other:?}")));
        }
        _ => &[],
    };
    Ok(Value::str(sum(contents)))
}

/// `ir.attachment._storage()`: where new files are kept, which is in the database where no
/// filestore is known. Odoo reads a file from where it is.
pub(crate) fn storage(store: &Store, _: &Ctx, _: &Records, _: Args) -> R {
    if !store.has_files()? {
        return Ok(Value::str("db"));
    }
    let sql = "SELECT value FROM ir_config_parameter WHERE key = 'ir_attachment.location'";
    let rows = store.ask(sql, &Value::list(Vec::new()))?;
    let said = rows.into_iter().flatten().next().filter(Value::truthy);
    Ok(said.unwrap_or_else(|| Value::str("file")))
}

/// `ir.attachment._get_path(bin_data, sha)`: the name of the file and where it is.
pub(crate) fn path(_: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let sum = text(&args, 1, "sha")?;
    let name = format!("{}/{sum}", &sum[..2]);
    let name = Value::str(name);
    Ok(Value::tuple(vec![name.clone(), name]))
}

/// `ir.attachment._file_write(bin_value, checksum)`.
pub(crate) fn write(store: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    let (contents, sum) = (bytes(&args, 0, "bin_value")?, text(&args, 1, "checksum")?);
    let name = format!("{}/{sum}", &sum[..2]);
    store.keep_file(&name, Some(contents))?;
    Ok(Value::str(name))
}

/// `ir.attachment._file_delete(fname)`: Odoo's cleaning takes it away later.
pub(crate) fn delete(store: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    store.keep_file(text(&args, 0, "fname")?, None)?;
    Ok(Value::None)
}

/// `ir.attachment._file_read(fname, size)`.
pub(crate) fn read(store: &Store, _: &Ctx, _: &Records, args: Args) -> R {
    if given(&args, 1, "size").is_some_and(Value::truthy) {
        return Err(Exc::not_lowered("a part of a file"));
    }
    let name = text(&args, 0, "fname")?;
    let found = store.file(name)?;
    let found = found.ok_or_else(|| {
        Exc::not_lowered(format!("the file {name}, for which no filestore is given"))
    })?;
    let contents = print::decoded(&found).ok_or_else(|| Exc::type_error("no base64"))?;
    Ok(Value::Bytes(contents.into()))
}

/// `base64.b64encode(s)`.
pub(crate) fn encoded(_: &Store, _: &Ctx, args: Args) -> R {
    let encoded = server::base64(bytes(&args, 0, "s")?);
    Ok(Value::Bytes(encoded.into_bytes().into()))
}

/// `base64.b64decode(s)`.
pub(crate) fn decoded(_: &Store, _: &Ctx, args: Args) -> R {
    let text = match given(&args, 0, "s") {
        Some(Value::Str(text)) => text.to_string(),
        Some(Value::Bytes(text)) => String::from_utf8_lossy(text).into_owned(),
        other => return Err(Exc::type_error(format!("b64decode() of {other:?}"))),
    };
    let decoded = print::decoded(&text).ok_or_else(|| Exc::not_lowered("this base64"))?;
    Ok(Value::Bytes(decoded.into()))
}

/// `mimetypes.guess_type(name)`, of the names that Odoo gives its files here.
pub(crate) fn kind_by_name(_: &Store, _: &Ctx, args: Args) -> R {
    let name = text(&args, 0, "url")?.to_ascii_lowercase();
    let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
    let kind = match ending {
        "pdf" => "application/pdf",
        "xml" => "application/xml",
        "txt" => "text/plain",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => return Err(Exc::not_lowered(format!("what the file {name} is"))),
    };
    Ok(Value::tuple(vec![Value::str(kind), Value::None]))
}

/// `guess_mimetype(bin_data)`, by how a file begins.
pub(crate) fn kind(_: &Store, _: &Ctx, args: Args) -> R {
    let begins = bytes(&args, 0, "bin_data")?;
    let known: [(&[u8], &str); 3] = [
        (b"%PDF-", "application/pdf"),
        (b"\x89PNG\r\n\x1a\n", "image/png"),
        (b"\xff\xd8\xff", "image/jpeg"),
    ];
    let kind = known.iter().find(|(first, _)| begins.starts_with(first));
    let (_, kind) = kind.ok_or_else(|| Exc::not_lowered("what a file is, by what is in it"))?;
    Ok(Value::str(*kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::print::tests::{letter, A4};

    fn with_a_file(level: Option<PdfA>) -> Vec<u8> {
        let file = Attachment {
            name: "factur-x.xml".to_owned(),
            data: b"<a>\xc3\xa9</a>".to_vec().into(),
            mime: "text/xml".to_owned(),
            description: None,
            relationship: "Alternative".to_owned(),
        };
        print::pdf_with(&letter(""), &A4, vec![file], level).unwrap()
    }

    fn has(pdf: &[u8], text: &[u8]) -> bool {
        pdf.windows(text.len()).any(|of| of == text)
    }

    #[test]
    fn a_pdf_names_the_files_in_it() {
        let without = print::pdf_with(&letter(""), &A4, Vec::new(), None).unwrap();
        assert_eq!(names(&without).unwrap(), Vec::<String>::new());
        assert_eq!(names(&with_a_file(None)).unwrap(), ["factur-x.xml"]);
        assert!(names(b"%PDF-1.4 and nothing").is_err());
    }

    /// Its file stays in it.
    #[test]
    fn what_is_said_of_a_pdf_takes_the_place_of_what_was() {
        let level = PdfA {
            part: 3,
            level: 'A',
        };
        let pdf = told(&with_a_file(Some(level)), b"<said>by Odoo</said>").unwrap();
        assert!(has(&pdf, b"<said>by Odoo</said>"));
        assert_eq!(names(&pdf).unwrap(), ["factur-x.xml"]);
        // Once, and what was there is gone.
        let begins = b"<?xpacket begin=";
        let times = pdf.windows(begins.len()).filter(|of| of == begins);
        assert_eq!(times.count(), 1);
    }

    /// As Python's `hashlib.sha1`.
    #[test]
    fn a_file_is_named_by_its_sum() {
        assert_eq!(sum(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(sum(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
