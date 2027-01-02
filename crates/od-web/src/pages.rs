//! The pages: templates in the zones of a2ui-layout, and what is in them.

use a2ui_layout::{frame, LayoutMode, Region};
use askama::Template;
use lance_graph_contract::rbac::Operation;
use od_invoice::behaviour::at;
use od_invoice::buttons::Button;
use od_invoice::form::{self, Page as Form, Problem, Why};
use od_invoice::lines::{self, Credit, Opens, Outstanding, Paid, Tab, Total, ASSIGN, REMOVE};
use od_invoice::menus::{self, Menu};
use od_invoice::question::{Part, Question};
use od_invoice::read::{Company, Document, Kind, Label, Listed};
use od_invoice::wizard::{Entry, Field, Input, Window as Wizard};
use ogar_render_askama::field_view::{render_field_view, FieldView};
use web_login::urlencode;

use crate::rights::{Placed, READ};

const CONF: &str = include_str!("../data/pages.conf");

/// The models that the pages have lists of.
pub const MOVE: &str = "account.move";
pub const PAYMENT: &str = "account.payment";
pub const PARTNER: &str = "res.partner";
pub const PRODUCT: &str = "product.template";
pub const MODELS: [&str; 4] = [MOVE, PAYMENT, PARTNER, PRODUCT];

/// A list: a word of the address, its name in Odoo's menu, and its model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    pub key: String,
    pub menu: String,
    pub model: &'static str,
}

/// `data/pages.conf`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Conf {
    pub form: Vec<String>,
    /// The buttons, by the models and the methods that they call.
    pub deeds: Vec<(String, String)>,
    /// Those that only show the document, and whether they do as a file.
    pub sees: Vec<(String, bool)>,
    pub shelves: Vec<Shelf>,
}

impl Conf {
    /// # Errors
    ///
    /// When a line says nothing.
    pub fn read() -> Result<Self, String> {
        let mut conf = Self::default();
        let lines = CONF.lines().map(str::trim);
        for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let wrong = || format!("pages.conf: {line}");
            match line.split_once('=').ok_or_else(wrong)? {
                ("form", field) => conf.form.push(field.to_owned()),
                ("do", deed) => {
                    let (model, method) = deed.split_once('|').unwrap_or((MOVE, deed));
                    conf.deeds.push((model.to_owned(), method.to_owned()));
                }
                ("see", see) => match see.split_once('|').ok_or_else(wrong)? {
                    (method, how @ ("page" | "file")) => {
                        conf.sees.push((method.to_owned(), how == "file"));
                    }
                    _ => return Err(wrong()),
                },
                ("shelf", shelf) => {
                    let (key, menu) = shelf.split_once('|').ok_or_else(wrong)?;
                    let model = menus::model(menu)?;
                    let model = MODELS.iter().find(|of| model.as_deref() == Some(**of));
                    conf.shelves.push(Shelf {
                        key: key.to_owned(),
                        menu: menu.to_owned(),
                        model: model.ok_or_else(wrong)?,
                    });
                }
                _ => return Err(wrong()),
            }
        }
        Ok(conf)
    }

    /// Whether the pages have this button. One that asks something before is not
    /// here, nor one whose method is not compiled.
    #[must_use]
    pub fn has(&self, model: &str, button: &Button) -> bool {
        let mut deeds = self.deeds.iter();
        let known = deeds.any(|(of, method)| of == model && *method == button.name);
        known && button.address.is_some() && button.confirm.is_empty()
    }

    /// Whether a button only shows the document, and whether it does as a file.
    #[must_use]
    pub fn shows(&self, button: &Button) -> Option<bool> {
        let of = self.sees.iter().find(|(name, _)| *name == button.name);
        of.map(|(_, as_file)| *as_file)
    }
}

/// A way from the move that is open: a word of the address, its caption, and what
/// it leads to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way {
    pub word: &'static str,
    pub caption: &'static str,
    pub kind: Kind,
    /// Where it stands, `ON :: DO`. A report has no class yet, and so no address.
    pub address: Option<u32>,
}

impl Way {
    /// What somebody has to be allowed for it. All of them read.
    #[must_use]
    pub fn needs(self) -> Operation<'static> {
        match self.kind {
            Kind::Invoice | Kind::Proforma | Kind::Electronic | Kind::Receipt => READ,
        }
    }
}

pub const WAYS: [Way; 3] = [
    Way {
        word: "invoice",
        caption: "Rechnung",
        kind: Kind::Invoice,
        address: None,
    },
    Way {
        word: "proforma",
        caption: "Proforma",
        kind: Kind::Proforma,
        address: None,
    },
    Way {
        word: "electronic",
        caption: "E-Rechnung",
        kind: Kind::Electronic,
        address: Some(at::MOVE_ELECTRONIC),
    },
];

/// The paper of a payment, which a button opens.
pub const RECEIPT: Way = Way {
    word: "receipt",
    caption: "Zahlungsbeleg",
    kind: Kind::Receipt,
    address: None,
};

#[must_use]
pub fn way(word: &str) -> Option<Way> {
    let mut all = WAYS.into_iter().chain([RECEIPT]);
    all.find(|way| way.word == word)
}

/// Where a page is: the address of what it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub company: i32,
    pub shelf: String,
    /// From 1.
    pub page: u32,
    pub open: Option<i32>,
    pub way: Way,
    /// The filters that somebody chose, or else those that the list begins with.
    pub filters: Option<Vec<String>>,
    /// The text that somebody looks for.
    pub search: String,
}

impl Place {
    #[must_use]
    pub fn href(&self) -> String {
        let mut href = format!("/moves/{}/{}?page={}", self.company, self.shelf, self.page);
        href += &self.narrowed();
        if let Some(open) = self.open {
            href += &format!("&open={open}");
        }
        // Without an open move it is the way of the next one.
        href += &format!("&show={}", self.way.word);
        if let Some(open) = self.open {
            // The line of the list, which is then in sight.
            href += &format!("#m{open}");
        }
        href
    }

    /// Where the lists have a record: a move by its type, a payment by that of its partner.
    #[must_use]
    pub fn of_record(&self, shelves: &[Shelf], model: &str, id: i32, kind: &str) -> Option<Self> {
        let lists = match model {
            MOVE => menus::of_type(kind),
            _ => menus::of_partner_type(kind),
        };
        let shelf = |list: &String| shelves.iter().find(|of| of.menu == *list);
        let lists = lists.unwrap_or_default();
        let shelf = lists.iter().find_map(shelf)?;
        Some(Self {
            shelf: shelf.key.clone(),
            page: 1,
            open: Some(id),
            filters: None,
            search: String::new(),
            ..self.clone()
        })
    }

    /// What the list is narrowed by.
    fn narrowed(&self) -> String {
        let mut part = String::new();
        if let Some(filters) = &self.filters {
            part += &format!("&filter={}", urlencode(&filters.join(",")));
        }
        if !self.search.is_empty() {
            part += &format!("&search={}", urlencode(&self.search));
        }
        part
    }

    /// Where a button of the move that is open sends its form.
    #[must_use]
    pub fn deed(&self, name: &str) -> Option<String> {
        let (open, way) = (self.open?, self.way.word);
        let (company, shelf, page) = (self.company, &self.shelf, self.page);
        Some(format!(
            "/moves/{company}/{shelf}/{open}/{name}?page={page}&show={way}{}",
            self.narrowed()
        ))
    }

    /// The form of a move, or of a new one. It leads back here.
    #[must_use]
    pub fn form(&self, id: Option<i32>) -> String {
        let id = id.map_or("new".to_owned(), |id| id.to_string());
        format!(
            "/forms/{}/{}/{id}?page={}&show={}{}",
            self.company,
            self.shelf,
            self.page,
            self.way.word,
            self.narrowed()
        )
    }

    /// The document itself, as the half on the right has it.
    #[must_use]
    pub fn document(&self) -> Option<String> {
        let open = self.open?;
        Some(format!(
            "/documents/{}/{open}/{}",
            self.company, self.way.word
        ))
    }

    /// The document of Odoo's buttons, which is the invoice: on a page of its own, or
    /// as a file.
    #[must_use]
    pub fn shown(&self, as_file: bool) -> Option<String> {
        let (company, open, word) = (self.company, self.open?, WAYS[0].word);
        let file = if as_file { "?file=1" } else { "" };
        Some(format!("/documents/{company}/{open}/{word}{file}"))
    }
}

/// A link, and whether it leads to where the page is.
struct Link {
    href: String,
    caption: String,
    here: bool,
    address: String,
}

/// A filter.
enum Narrow {
    /// It leads to where it is the other way round.
    One(Link),
    Period(Periods),
}

/// A filter by a period.
struct Periods {
    /// What it is called, with what is chosen.
    caption: String,
    is_set: bool,
    /// What can be taken, by groups. Each leads to where it is the other way round.
    groups: Vec<Vec<Link>>,
}

struct Line {
    id: i32,
    href: String,
    here: bool,
    cells: Vec<Shown>,
}

struct Shown {
    text: String,
    number: bool,
}

/// A tab of the form with its lines.
struct Tabbed<'a> {
    caption: &'a str,
    columns: Vec<Shown>,
    /// Each with its class.
    lines: Vec<(&'static str, Vec<Wide>)>,
    sums: Vec<Shown>,
    totals: Vec<Sum<'a>>,
    outstanding: Option<(&'a Outstanding, Vec<Offer<'a>>)>,
}

/// An amount below the lines, and for a payment what is said of it, where it is shown,
/// and where it is undone.
struct Sum<'a> {
    of: &'a Total,
    paid: Option<(&'a Paid, Option<Link>, Option<Deed>)>,
}

/// What could pay an invoice, where it is shown, and where it is added.
struct Offer<'a> {
    of: &'a Credit,
    opens: Option<Link>,
    add: Option<Deed>,
}

/// A button that is for one of several things.
struct Deed {
    link: Link,
    with: i32,
}

/// A cell that may be as wide as several columns.
struct Wide {
    text: String,
    number: bool,
    span: usize,
}

#[derive(Template)]
#[template(path = "page.html")]
struct Page<'a> {
    title: &'a str,
    theme: &'a str,
    /// The zones, whose parts are templates too.
    body: &'a str,
}

#[derive(Template)]
#[template(path = "top.html")]
struct Top<'a> {
    company: &'a str,
}

#[derive(Template)]
#[template(path = "nav.html")]
struct Nav {
    /// The lists, below what they stand under.
    sections: Vec<(String, Vec<Link>)>,
    companies: Vec<Link>,
}

#[derive(Template)]
#[template(path = "halves.html")]
struct Halves<'a> {
    caption: &'a str,
    /// The caption of what the list is searched by, and the text.
    search: (&'a str, &'a str),
    /// What the form of the search sends besides.
    kept: Vec<(&'a str, String)>,
    /// The filters by their groups.
    filters: Vec<Vec<Narrow>>,
    columns: Vec<Shown>,
    lines: Vec<Line>,
    before: Option<String>,
    after: Option<String>,
    /// The buttons, whose links are where their forms go.
    deeds: Vec<Link>,
    /// Those that only show the document.
    sees: Vec<Link>,
    /// To a new move, and to change the one that is open.
    make: Option<Link>,
    edit: Option<Link>,
    /// What a line is called that has no name yet.
    unnamed: &'a str,
    /// The form, of ogar-render-askama.
    form: &'a str,
    /// The payment or the contact that is open, which has the other half. The form and the
    /// tabs are then there.
    has_card: bool,
    tabs: Vec<Tabbed<'a>>,
    document: Option<String>,
}

#[derive(Template)]
#[template(path = "rail.html")]
struct Rail {
    ways: Vec<Link>,
}

#[derive(Template)]
#[template(path = "electronic.html")]
struct Electronic<'a> {
    name: &'a str,
    missing: &'a [String],
    content: &'a str,
    href: &'a str,
}

#[derive(Template)]
#[template(path = "notice.html")]
struct Notice<'a> {
    title: &'a str,
    text: &'a str,
    back: Option<&'a str>,
}

#[derive(Template)]
#[template(path = "question.html")]
struct Asks<'a> {
    question: &'a Question,
    href: &'a str,
    back: &'a str,
}

#[derive(Template)]
#[template(path = "wizard.html")]
struct Fills<'a> {
    window: &'a Wizard,
    told: Option<&'a str>,
    href: &'a str,
    back: &'a str,
}

type Rendered = Result<String, askama::Error>;

fn is_number(label: &Label) -> bool {
    matches!(&*label.kind, "monetary" | "float" | "integer")
}

/// What a page of moves shows.
pub struct Moves<'a> {
    pub place: &'a Place,
    pub shelves: &'a [Shelf],
    /// The lists that the user has in Odoo's menu.
    pub menus: &'a [Menu],
    pub companies: &'a [Company],
    pub listed: &'a Listed,
    /// Whether the list goes on after this page.
    pub more: bool,
    /// The move that is open, with the places of its fields.
    pub open: Option<(&'a Listed, &'a [Placed])>,
    /// The payment or the contact that is open, with the places of its fields.
    pub card: Option<(i32, &'a Form, &'a [Placed])>,
    /// The tabs with its lines.
    pub tabs: &'a [Tab],
    /// Those of its buttons that somebody may press here.
    pub buttons: &'a [Button],
    /// Those that only show the document, and whether they do as a file.
    pub sees: &'a [(Button, bool)],
    /// What the receipt of the payment that is open is called.
    pub receipt: Option<&'a str>,
    pub ways: &'a [Way],
    /// Whether somebody may add a payment to the move that is open, and undo one.
    pub adds: bool,
    pub undoes: bool,
    /// Whether somebody may make a move here, and change the one that is open.
    pub makes: bool,
    pub changes: bool,
}

/// A tab as a table. A section and a note are as wide as what they leave free.
fn tabbed<'a>(of: &Moves<'a>, tab: &'a Tab) -> Tabbed<'a> {
    let numbers: Vec<bool> = tab.columns.iter().map(is_number).collect();
    let cell = |(text, number): (&String, &bool)| Shown {
        text: text.clone(),
        number: *number,
    };
    let lines = tab.lines.iter().map(|line| {
        let class = match line.kind {
            lines::Kind::Amounts => "",
            lines::Kind::Section => "section",
            lines::Kind::Subsection => "subsection",
            lines::Kind::Note => "note",
        };
        let own = line.kind == lines::Kind::Amounts;
        let cells = line.cells.iter().zip(&numbers).enumerate();
        let cells = cells.filter(|(at, (text, _))| own || *at == 0 || !text.is_empty());
        let mut cells: Vec<Wide> = cells
            .map(|(_, (text, number))| Wide {
                text: text.clone(),
                number: *number,
                span: 1,
            })
            .collect();
        let free = numbers.len() - cells.len();
        if let Some(first) = cells.first_mut() {
            first.span += free;
        }
        (class, cells)
    });
    Tabbed {
        caption: &tab.caption,
        columns: tab
            .columns
            .iter()
            .map(|label| Shown {
                text: label.text.clone(),
                number: is_number(label),
            })
            .collect(),
        lines: lines.collect(),
        sums: tab.sums.iter().zip(&numbers).map(cell).collect(),
        totals: tab.totals.iter().map(|total| sum(of, total)).collect(),
        outstanding: tab.outstanding.as_ref().map(|all| {
            let offer = |credit: &'a Credit| Offer {
                of: credit,
                opens: opened(of, credit.opens.as_ref(), &credit.name),
                add: deed(
                    of,
                    of.adds,
                    (ASSIGN, at::MOVE_ASSIGN),
                    credit.item,
                    &all.adds,
                ),
            };
            (all, all.lines.iter().map(offer).collect())
        }),
    }
}

/// Where the lists have the record of a payment.
fn opened(of: &Moves<'_>, opens: Option<&Opens>, caption: &str) -> Option<Link> {
    let opens = opens?;
    let to = of
        .place
        .of_record(of.shelves, opens.model, opens.id, &opens.kind)?;
    Some(Link {
        href: to.href(),
        caption: caption.to_owned(),
        here: false,
        address: String::new(),
    })
}

/// A button below the lines, where somebody may press it.
fn deed(
    of: &Moves<'_>,
    may: bool,
    (name, address): (&str, u32),
    with: i32,
    caption: &str,
) -> Option<Deed> {
    let href = of.place.deed(name).filter(|_| may)?;
    Some(Deed {
        link: Link {
            href,
            caption: caption.to_owned(),
            here: false,
            address: shown_address(Some(address)),
        },
        with,
    })
}

fn sum<'a>(of: &Moves<'_>, total: &'a Total) -> Sum<'a> {
    let paid = total.paid.as_ref().map(|paid| {
        let undo = paid.undo.as_deref();
        let undo = undo.and_then(|caption| {
            let by = (REMOVE, at::MOVE_REMOVE);
            deed(of, of.undoes, by, paid.partial, caption)
        });
        (paid, opened(of, paid.opens.as_ref(), &paid.view), undo)
    });
    Sum { of: total, paid }
}

/// The lines of a card, as the addresses of a contact, if it has some.
fn of_card(list: &od_invoice::form::Lines) -> Option<Tabbed<'_>> {
    if list.rows.is_empty() {
        return None;
    }
    let text = |row: &od_invoice::form::Row, at: usize| {
        let cell = row.cells[at].as_ref();
        cell.map_or(String::new(), |cell| cell.text.clone())
    };
    // A column of which no line has anything is not there.
    let all = 0..list.columns.len();
    let has = |at: &usize| list.rows.iter().any(|row| !text(row, *at).is_empty());
    let there: Vec<usize> = all.filter(has).collect();
    let line = |row: &od_invoice::form::Row| {
        let cells = there.iter().map(|at| Wide {
            text: text(row, *at),
            number: is_number(&list.columns[*at]),
            span: 1,
        });
        ("", cells.collect())
    };
    let column = |at: &usize| Shown {
        text: list.columns[*at].text.clone(),
        number: is_number(&list.columns[*at]),
    };
    Some(Tabbed {
        caption: &list.caption,
        columns: there.iter().map(column).collect(),
        lines: list.rows.iter().map(line).collect(),
        sums: Vec::new(),
        totals: Vec::new(),
        outstanding: None,
    })
}

fn shown_address(address: Option<u32>) -> String {
    address.map_or(String::new(), |a| format!("{a:#010X}"))
}

/// The page with its two halves.
///
/// # Errors
///
/// When a template cannot be written.
pub fn moves(theme: &str, of: &Moves<'_>) -> Rendered {
    let place = of.place;
    let link = |place: Place, caption: &str, here| Link {
        href: place.href(),
        caption: caption.to_owned(),
        here,
        address: String::new(),
    };
    let closed = Place {
        page: 1,
        open: None,
        filters: None,
        search: String::new(),
        ..place.clone()
    };
    let mut sections: Vec<(String, Vec<Link>)> = Vec::new();
    let mut caption = "";
    let mut open_menu = None;
    for menu in of.menus {
        let Some(shelf) = of.shelves.iter().find(|shelf| shelf.menu == menu.name) else {
            continue;
        };
        let to = Place {
            shelf: shelf.key.clone(),
            ..closed.clone()
        };
        let here = shelf.key == place.shelf;
        if here {
            caption = &menu.caption;
            open_menu = Some(menu);
        }
        let link = link(to, &menu.caption, here);
        match sections.last_mut() {
            Some((section, links)) if *section == menu.section => links.push(link),
            _ => sections.push((menu.section.clone(), vec![link])),
        }
    }
    let companies = of.companies.iter().map(|company| {
        let to = Place {
            company: company.id,
            ..closed.clone()
        };
        link(to, &company.name, company.id == place.company)
    });
    let nav = Nav {
        sections,
        companies: companies.collect(),
    };
    let company = of.companies.iter().find(|c| c.id == place.company);
    let numbers: Vec<bool> = of.listed.labels.iter().map(is_number).collect();
    let lines = of.listed.rows.iter().map(|row| {
        let to = Place {
            open: Some(row.id),
            ..place.clone()
        };
        let cells = row.values.iter().zip(&numbers);
        Line {
            id: row.id,
            href: to.href(),
            here: place.open == Some(row.id),
            cells: cells
                .map(|(text, number)| Shown {
                    text: text.clone(),
                    number: *number,
                })
                .collect(),
        }
    });
    let turned = |page: u32| {
        Place {
            page,
            ..place.clone()
        }
        .href()
    };
    let columns = of.listed.labels.iter().map(|label| Shown {
        text: label.text.clone(),
        number: is_number(label),
    });
    let form = match (of.open, of.card) {
        (Some((one, placed)), _) => form(one, placed)?,
        (None, Some((id, one, placed))) => card(id, one, placed)?,
        (None, None) => String::new(),
    };
    let tabs = match of.card {
        Some((_, one, _)) => one.lists.iter().filter_map(of_card).collect(),
        None => of.tabs.iter().map(|tab| tabbed(of, tab)).collect(),
    };
    let is_move = open_menu.is_none_or(|menu| menu.model == MOVE);
    let deeds = of.buttons.iter().filter_map(|button| {
        Some(Link {
            href: place.deed(&button.name)?,
            caption: button.caption.clone(),
            here: false,
            address: shown_address(button.address),
        })
    });
    let sees = of.sees.iter().filter_map(|(button, as_file)| {
        Some(Link {
            href: place.shown(*as_file)?,
            caption: button.caption.clone(),
            here: false,
            address: shown_address(button.address),
        })
    });
    let receipt = place.open.zip(of.receipt).map(|(id, caption)| Link {
        href: format!("/documents/{}/{id}/{}?file=1", place.company, RECEIPT.word),
        caption: caption.to_owned(),
        here: false,
        address: shown_address(RECEIPT.address),
    });
    let chosen = place.filters.as_deref();
    let all = open_menu.map_or(&[][..], |menu| &menu.filters);
    let mut filters: Vec<(u64, Vec<Narrow>)> = Vec::new();
    for filter in all {
        let to = |period: &str| Place {
            page: 1,
            open: None,
            filters: open_menu.map(|menu| menu.toggled(chosen, &filter.name, period)),
            ..place.clone()
        };
        let is_set = Menu::is_set(filter, chosen);
        let narrow = match &filter.period {
            None => Narrow::One(link(to(""), &filter.caption, is_set)),
            Some(period) => {
                let taken = Menu::chosen(filter, chosen);
                let mut groups: Vec<(u64, Vec<Link>)> = Vec::new();
                for of in &period.options {
                    let link = link(to(&of.id), &of.caption, taken.contains(&&*of.id));
                    match groups.last_mut() {
                        Some((group, links)) if *group == of.group => links.push(link),
                        _ => groups.push((of.group, vec![link])),
                    }
                }
                Narrow::Period(Periods {
                    caption: match is_set {
                        true => format!("{}: {}", filter.caption, period.called(&taken)),
                        false => filter.caption.clone(),
                    },
                    is_set,
                    groups: groups.into_iter().map(|(_, links)| links).collect(),
                })
            }
        };
        match filters.last_mut() {
            Some((group, all)) if *group == filter.group => all.push(narrow),
            _ => filters.push((filter.group, vec![narrow])),
        }
    }
    let mut kept = vec![("show", place.way.word.to_owned())];
    if let Some(chosen) = chosen {
        kept.push(("filter", chosen.join(",")));
    }
    let halves = Halves {
        caption,
        search: (open_menu.map_or("", |menu| &menu.search), &place.search),
        kept,
        filters: filters.into_iter().map(|(_, links)| links).collect(),
        columns: columns.collect(),
        lines: lines.collect(),
        before: (place.page > 1).then(|| turned(place.page - 1)),
        after: of.more.then(|| turned(place.page + 1)),
        deeds: deeds.collect(),
        sees: sees.chain(receipt).collect(),
        make: open_menu
            .filter(|menu| of.makes && menu.fills())
            .map(|menu| to_form(place, &menu.model, None)),
        edit: place
            .open
            .filter(|_| of.changes)
            .zip(open_menu)
            .map(|(id, menu)| to_form(place, &menu.model, Some(id))),
        unnamed: if is_move { "Entwurf" } else { "–" },
        form: &form,
        has_card: of.card.is_some(),
        tabs,
        document: of.open.and_then(|_| place.document()),
    };
    let ways = of.ways.iter().filter(|_| of.open.is_some()).map(|way| {
        let to = Place {
            way: *way,
            ..place.clone()
        };
        let mut link = link(to, way.caption, *way == place.way);
        link.address = shown_address(way.address);
        link
    });
    let rail = Rail {
        ways: ways.collect(),
    };
    let top = Top {
        company: company.map_or("", |c| &c.name),
    };
    let body = frame(
        LayoutMode::MainWide,
        &[
            (Region::TopBar, &top.render()?),
            (Region::LeftNav, &nav.render()?),
            (Region::Center, &halves.render()?),
            (Region::RightPanel, &rail.render()?),
        ],
    );
    Page {
        title: caption,
        theme,
        body: &body,
    }
    .render()
}

/// The link to the form of a record, or to that of a new one.
fn to_form(place: &Place, model: &str, id: Option<i32>) -> Link {
    Link {
        href: place.form(id),
        caption: String::new(),
        here: false,
        address: shown_address(form::address(model, id.is_none())),
    }
}

/// The form of a record on its page.
#[derive(Template)]
#[template(path = "form.html")]
struct Filled<'a> {
    title: &'a str,
    page: &'a Form,
    problems: &'a [Problem],
    told: Vec<String>,
    href: &'a str,
    back: &'a str,
    address: String,
    document: Option<String>,
    /// Why there is none.
    nothing: &'a str,
}

impl Filled<'_> {
    fn of(&self, name: &str) -> Option<&Problem> {
        self.problems.iter().find(|problem| problem.name == name)
    }

    fn is_wrong(&self, name: &str) -> bool {
        self.of(name).is_some()
    }

    fn has_wrong(&self, fields: &[Field]) -> bool {
        fields.iter().any(|field| self.is_wrong(&field.name))
    }

    /// Those of which one is to be chosen, since several have the name.
    fn picks(&self, name: &str) -> Option<&[(String, String)]> {
        match &self.of(name)?.why {
            Why::Several(all) => Some(all),
            _ => None,
        }
    }

    /// What somebody wrote that nothing is called, or else what is there.
    fn typed<'b>(&'b self, name: &str, now: &'b str) -> &'b str {
        match self.of(name).map(|problem| &problem.why) {
            Some(Why::Unknown(text)) => text,
            _ => now,
        }
    }
}

/// What of several is ticked, in short.
fn chosen(all: &[(String, String, bool)]) -> String {
    let all = all.iter().filter(|(.., now)| *now);
    let names: Vec<&str> = all.map(|(_, name, _)| &**name).collect();
    match names[..] {
        [] => "–".to_owned(),
        _ => names.join(", "),
    }
}

/// Whether there is nothing to see in a cell, and nothing to write into.
fn is_empty(cell: &Option<Field>) -> bool {
    cell.as_ref()
        .is_none_or(|of| of.input.is_none() && of.text.is_empty())
}

fn kind_of(row: &od_invoice::form::Row) -> &'static str {
    match row.kind {
        lines::Kind::Amounts => "",
        lines::Kind::Section => "section",
        lines::Kind::Subsection => "subsection",
        lines::Kind::Note => "note",
    }
}

/// What a page says of a field that is not clear.
fn said(problem: &Problem) -> String {
    let name = &problem.caption;
    match &problem.why {
        Why::Missing => format!("{name}: Das wird gebraucht."),
        Why::Wrong(text) if text.is_empty() => {
            format!("{name}: Das lässt sich nach der Änderung davor nicht mehr setzen.")
        }
        Why::Wrong(text) => format!("{name}: „{text}“ geht hier nicht."),
        Why::Unknown(text) => format!("{name}: „{text}“ gibt es nicht."),
        Why::Several(_) => format!("{name}: Mehrere heißen so. Bitte wählen Sie."),
    }
}

/// The form of a move, with what is not clear yet and what there is to say besides. It is
/// sent to where it is.
///
/// # Errors
///
/// When a template cannot be written.
pub fn fill(
    theme: &str,
    place: &Place,
    model: &str,
    form: &Form,
    problems: &[Problem],
    told: Option<&str>,
) -> Rendered {
    let is_move = model == MOVE;
    let title = match (&*form.name, place.open) {
        ("" | "/", None) if is_move => "Neuer Beleg",
        ("" | "/", None) if model == PARTNER => "Neuer Kontakt",
        ("" | "/", None) if model == PRODUCT => "Neues Produkt",
        ("" | "/", None) => "Neue Zahlung",
        ("" | "/", Some(_)) => "Entwurf bearbeiten",
        (name, _) => name,
    };
    let mut all: Vec<String> = told.map(str::to_owned).into_iter().collect();
    all.extend(form.warning.clone());
    all.extend(problems.iter().map(said));
    let filled = Filled {
        title,
        page: form,
        problems,
        told: all,
        href: &place.form(place.open),
        back: &place.href(),
        address: shown_address(form::address(model, place.open.is_none())),
        document: place.document().filter(|_| is_move),
        nothing: match model {
            MOVE => "Die Voransicht kommt, wenn der Beleg gespeichert ist.",
            PAYMENT => "Dazu gibt es keinen Beleg.",
            _ => "",
        },
    };
    let body = Top { company: "" }.render()? + &filled.render()?;
    Page {
        title,
        theme,
        body: &body,
    }
    .render()
}

fn concept(class: u16) -> &'static str {
    let mut all = od_ontology::class_ids::ALL.iter();
    all.find(|(_, c)| *c == class).map_or("", |(name, _)| name)
}

/// The form of a payment, a contact or a product as it is: what stands in it and is not empty, first
/// that of its head, and then tab by tab.
fn card(id: i32, one: &Form, placed: &[Placed]) -> Rendered {
    let Some(class) = placed.first().map(|place| place.class) else {
        return Ok(String::new());
    };
    let mut html = String::new();
    let tabs = one
        .first
        .iter()
        .chain(&one.more)
        .map(|(caption, fields)| (&**caption, fields));
    for (title, fields) in std::iter::once((&*one.name, &one.head)).chain(tabs) {
        let of = |field: &Field| {
            let place = placed.iter().find(|place| place.name == field.name)?;
            (!field.text.is_empty()).then(|| FieldView {
                position: place.position,
                label: field.caption.clone(),
                predicate: format!("odoo:{}", field.name),
                value: field.text.clone(),
            })
        };
        let fields: Vec<FieldView> = fields.iter().filter_map(of).collect();
        if !fields.is_empty() {
            let key = id.to_string();
            html += &render_field_view(class, concept(class), &key, title, &fields, &[])?;
        }
    }
    Ok(html)
}

/// The fields of a move at their places, for each of its graphs.
fn form(one: &Listed, placed: &[Placed]) -> Rendered {
    let Some(row) = one.rows.first() else {
        return Ok(String::new());
    };
    let of = |name: &str| one.labels.iter().position(|label| label.name == name);
    let shown = |name: &str| of(name).map_or("", |at| &*row.values[at]);
    let mut classes: Vec<u16> = Vec::new();
    for place in placed {
        if !classes.contains(&place.class) {
            classes.push(place.class);
        }
    }
    let mut html = String::new();
    for class in classes {
        let here = placed.iter().filter(|place| place.class == class);
        let fields: Vec<FieldView> = here
            .filter_map(|place| {
                let at = of(&place.name)?;
                Some(FieldView {
                    position: place.position,
                    label: one.labels[at].text.clone(),
                    predicate: format!("odoo:account_move.{}", place.name),
                    value: row.values[at].clone(),
                })
            })
            .collect();
        let title = match html.is_empty() {
            true => shown("name"),
            false => "Weitere Angaben",
        };
        let key = row.id.to_string();
        html += &render_field_view(class, concept(class), &key, title, &fields, &[])?;
    }
    Ok(html)
}

/// An electronic invoice, to be read in the half on the right.
///
/// # Errors
///
/// When the template cannot be written.
pub fn electronic(document: &Document, href: &str) -> Rendered {
    Electronic {
        name: &document.name,
        missing: &document.missing,
        content: &document.content,
        href,
    }
    .render()
}

/// What Odoo asks before a button does something. The answer goes to `href`.
///
/// # Errors
///
/// When the template cannot be written.
pub fn question(question: &Question, href: &str, back: &str) -> Rendered {
    Asks {
        question,
        href,
        back,
    }
    .render()
}

/// A window that is filled in, with what there is to say about it. It is sent to `href`.
///
/// # Errors
///
/// When the template cannot be written.
pub fn wizard(window: &Wizard, told: Option<&str>, href: &str, back: &str) -> Rendered {
    Fills {
        window,
        told,
        href,
        back,
    }
    .render()
}

/// A page that says why there is no other, with a way back where there is one.
///
/// # Errors
///
/// When the template cannot be written.
pub fn notice(title: &str, text: &str, back: Option<&str>) -> Rendered {
    Notice { title, text, back }.render()
}
