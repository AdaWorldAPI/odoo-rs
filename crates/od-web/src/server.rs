//! The addresses, and who may ask for them.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::{OriginalUri, Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::map_response;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use lance_graph_contract::rbac::Operation;
use od_invoice::buttons::Button;
use od_invoice::form::{self, Fills};
use od_invoice::read::{Kind, Wanted};
use ogar_auth::user::AuthenticatedUser;
use serde::Deserialize;
use web_login::{routes_with, urlencode, Admit, Login, OidcHttp};

use crate::odoo::{Failed, Filed, Odoo, Of, Pressed, Sent, AT_ONCE};
use crate::pages::{self, Conf, Place, Shelf, Way, MODELS, MOVE, WAYS};
use crate::rights::{Rights, READ};
use crate::settings::Settings;

/// How many moves a page of the list has.
const LINES: u32 = 30;
/// How long the first pages may take before the server says that it is ready.
const WARMS: Duration = Duration::from_secs(20);
/// The last page there is.
const PAGES: u32 = 100_000;
/// How long a text may be that somebody looks for.
const TEXT: usize = 200;

/// A page has no script, and nothing of it comes from elsewhere.
const PAGE: &str = "default-src 'none'; style-src 'self'; img-src 'self' data:; \
    font-src 'self'; frame-src 'self'; form-action 'self'; base-uri 'none'; \
    frame-ancestors 'none'";
/// Nor has a document. Odoo's has styles in its elements and the logo as data.
const DOCUMENT: &str = "default-src 'none'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data:; font-src 'self' data:; base-uri 'none'; form-action 'none'; \
    frame-ancestors 'self'; sandbox allow-same-origin allow-downloads";

struct Site {
    odoo: Odoo,
    login: Arc<Login>,
    rights: Rights,
    conf: Conf,
    /// What the lists of each model show, all of them together, and its form.
    columns: BTreeMap<&'static str, (Vec<String>, Vec<String>)>,
    theme: &'static str,
}

type Shared = State<Arc<Site>>;

/// The pages behind the sign-in, and `/health` and the style sheets in front of it.
///
/// # Errors
///
/// When the settings or what is compiled in do not fit together.
pub fn app(settings: Settings, http: Box<dyn OidcHttp>) -> Result<Router, String> {
    let conf = Conf::read()?;
    let mut columns = BTreeMap::new();
    for model in MODELS {
        let form = match model {
            MOVE => conf.form.clone(),
            // One that the form has by another addon is not in the registry here.
            model => {
                let known = od_ontology::field_census::registered(model);
                let mut all = form::shown_fields(model)?;
                all.retain(|name| known.contains_key(name));
                all
            }
        };
        columns.insert(model, (od_invoice::menus::columns(model)?, form));
    }
    let fields = columns.iter().map(|(model, (columns, form))| {
        let mut all = columns.clone();
        all.extend(form.iter().filter(|name| !columns.contains(name)).cloned());
        (*model, all)
    });
    let rights = Rights::new(settings.roles, &fields.collect::<Vec<_>>())?;
    let login = Login::new(settings.login, http).map_err(|e| e.to_string())?;
    let login = Arc::new(login);
    let users = rights.users();
    let site = Arc::new(Site {
        odoo: Odoo::new(
            settings.database,
            settings.filestore,
            settings.storage,
            settings.peppol_lookup,
        ),
        login: Arc::clone(&login),
        rights,
        conf,
        columns,
        theme: settings.theme.key,
    });
    let admit: Admit = {
        let site = Arc::clone(&site);
        Arc::new(move |who| {
            let held: Vec<String> = who
                .roles
                .iter()
                .map(|(org, key)| format!("{org}/{key}"))
                .collect();
            site.rights
                .user_of(held.iter().map(String::as_str))
                .is_some()
        })
    };
    let ready = Arc::new(AtomicBool::new(false));
    tokio::spawn(warm(Arc::clone(&site), users, Arc::clone(&ready)));
    let health = move || async move {
        match ready.load(Ordering::Acquire) {
            true => (StatusCode::OK, "ok\n"),
            false => (StatusCode::SERVICE_UNAVAILABLE, "not yet\n"),
        }
    };
    Ok(Router::new()
        .route("/", get(home))
        .route("/moves/:company/:shelf", get(moves))
        .route("/moves/:company/:shelf/:id/:deed", post(press))
        .route("/forms/:company/:shelf/:id", get(form).post(form_sent))
        .route("/documents/:company/:id/:way", get(document))
        .with_state(site)
        .merge(routes_with(login, admit))
        .layer(map_response(unstored))
        .route("/health", get(health))
        .route("/static/:name", get(sheet))
        // Odoo's documents ask for the styles that Odoo's server has.
        .route("/web/assets/*path", get(asset))
        .layer(map_response(plain)))
}

/// Show some pages to nobody, so that the first who comes does not wait for what each
/// thread works out once. A server that was not told of a user, or whose database is
/// away, is ready all the same.
async fn warm(site: Arc<Site>, users: Vec<i32>, ready: Arc<AtomicBool>) {
    let all = async {
        // Each on a thread of its own, since all of them ask at once.
        let mut asked = tokio::task::JoinSet::new();
        for user in users.iter().cycle().take(AT_ONCE * users.len().min(1)) {
            asked.spawn(look(Arc::clone(&site), *user));
        }
        while asked.join_next().await.is_some() {}
        // What the first ones asked for is in the lanes for those after them.
        for user in &users {
            look(Arc::clone(&site), *user).await;
        }
    };
    let since = Instant::now();
    let done = tokio::time::timeout(WARMS, all).await;
    let how = if done.is_ok() { "warm" } else { "not yet warm" };
    eprintln!("od-web: {how} after {} ms", since.elapsed().as_millis());
    ready.store(true, Ordering::Release);
}

/// The first page of a user, with the first move and its document.
async fn look(site: Arc<Site>, user: i32) {
    let (Ok(Some(company)), Some(shelf)) = (site.odoo.home(user).await, site.conf.shelves.first())
    else {
        return;
    };
    let wanted = |open: Option<i32>| Wanted {
        company,
        menu: shelf.menu.clone(),
        filters: None,
        search: String::new(),
        columns: site.columns[shelf.model].0.clone(),
        range: (0, LINES + 1),
        open,
        form: site.columns[shelf.model].1.clone(),
        buttons: true,
    };
    let Ok(Some((_, found))) = site.odoo.moves(user, wanted(None)).await else {
        return;
    };
    if let Some(first) = found.listed.rows.first() {
        let open = Some(first.id);
        let _ = site.odoo.moves(user, wanted(open)).await;
        let _ = site
            .odoo
            .document(user, company, first.id, Kind::Invoice)
            .await;
    }
}

/// What only some may see is kept by nobody.
async fn unstored(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn plain(mut response: Response) -> Response {
    let headers = response.headers_mut();
    let nosniff = HeaderValue::from_static("nosniff");
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, nosniff);
    let none = HeaderValue::from_static("no-referrer");
    headers.insert(header::REFERRER_POLICY, none);
    let policy = header::CONTENT_SECURITY_POLICY;
    headers
        .entry(policy)
        .or_insert(HeaderValue::from_static(PAGE));
    response
}

/// Somebody who signed in, and the user of Odoo that they read as.
struct Reader {
    who: AuthenticatedUser,
    user: i32,
}

impl Site {
    fn shelf(&self, key: &str) -> Result<&Shelf, Response> {
        let known = self.conf.shelves.iter().find(|known| known.key == key);
        known.ok_or_else(nothing)
    }

    /// The ways from a move that somebody may take.
    fn ways(&self, who: &AuthenticatedUser) -> Vec<Way> {
        let may = |way: &Way| self.rights.may(who, MOVE, way.needs());
        WAYS.into_iter().filter(may).collect()
    }

    fn may_press(&self, who: &AuthenticatedUser, model: &str, method: &str) -> bool {
        let act = Operation::Act { action: method };
        self.rights.may(who, model, act)
    }
}

/// Who asks. Nobody is sent to the sign-in and back to where they wanted to be.
async fn reader(site: &Site, headers: &HeaderMap, uri: &Uri) -> Result<Reader, Response> {
    let name = site.login.config().session_cookie();
    for value in headers.get_all(header::COOKIE) {
        let Some(cookie) = web_login::cookie(value.to_str().ok(), &name) else {
            continue;
        };
        site.login.restore(cookie).await;
        let Some(login) = site.login.verified(cookie) else {
            continue;
        };
        let who = login.into_authenticated_user();
        let user = site
            .rights
            .user_of(who.user.roles.iter().map(String::as_str));
        let user = user.filter(|_| site.rights.may(&who, MOVE, READ));
        return match user {
            Some(user) => Ok(Reader { who, user }),
            None => Err(notice(
                StatusCode::FORBIDDEN,
                "Kein Zugang",
                "Für Ihr Konto ist hier nichts freigegeben.",
            )),
        };
    }
    let wanted = uri.path_and_query().map_or("/", |at| at.as_str());
    let to = format!("/auth/login?return_to={}", urlencode(wanted));
    Err(see(&to))
}

fn see(to: &str) -> Response {
    (StatusCode::SEE_OTHER, [(header::LOCATION, to)]).into_response()
}

fn notice(status: StatusCode, title: &str, text: &str) -> Response {
    page(status, pages::notice(title, text, None))
}

fn page(status: StatusCode, html: Result<String, askama::Error>) -> Response {
    match html {
        Ok(html) => (status, Html(html)).into_response(),
        Err(e) => {
            eprintln!("od-web: a template: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn failed(why: &Failed) -> Response {
    failed_at(why, None)
}

/// The same for a button of the move that `back` leads to.
fn failed_at(why: &Failed, back: Option<&str>) -> Response {
    let notice = |status, title, text| page(status, pages::notice(title, text, back));
    match why {
        Failed::Refused(what) => notice(StatusCode::FORBIDDEN, "Odoo erlaubt das nicht", what),
        Failed::Unsupported(what) => {
            eprintln!("od-web: unsupported: {what}");
            // Below the first line is where it was.
            let what = what.lines().next().unwrap_or_default();
            notice(
                StatusCode::NOT_IMPLEMENTED,
                "Das geht hier noch nicht",
                what,
            )
        }
        Failed::Away => notice(
            StatusCode::SERVICE_UNAVAILABLE,
            "Die Datenbank antwortet nicht",
            "Bitte versuchen Sie es später noch einmal.",
        ),
        Failed::Busy => notice(
            StatusCode::CONFLICT,
            "Gerade wird anderes gebucht",
            "Es wurde nichts geändert. Bitte versuchen Sie es noch einmal.",
        ),
        Failed::Unsure => notice(
            StatusCode::GATEWAY_TIMEOUT,
            "Keine Antwort",
            "Ob das ausgeführt wurde, ist nicht sicher. Bitte sehen Sie sich den Beleg an.",
        ),
    }
}

fn nothing() -> Response {
    notice(
        StatusCode::NOT_FOUND,
        "Nicht gefunden",
        "Hier ist nichts, oder nichts, was Sie sehen dürfen.",
    )
}

async fn home(State(site): Shared, headers: HeaderMap, uri: Uri) -> Result<Response, Response> {
    let reader = reader(&site, &headers, &uri).await?;
    let company = site.odoo.home(reader.user).await.map_err(|e| failed(&e))?;
    let (Some(company), Some(shelf)) = (company, site.conf.shelves.first()) else {
        return Err(nothing());
    };
    Ok(see(&format!("/moves/{company}/{}", shelf.key)))
}

#[derive(Deserialize)]
struct Asked {
    page: Option<u32>,
    open: Option<i32>,
    show: Option<String>,
    /// The names of filters, with commas.
    filter: Option<String>,
    search: Option<String>,
}

impl Asked {
    fn filters(&self) -> Option<Vec<String>> {
        let names = self.filter.as_ref()?.split(',').filter(|n| !n.is_empty());
        Some(names.map(str::to_owned).collect())
    }

    fn search(&self) -> String {
        let text = self.search.as_deref().unwrap_or_default().trim();
        text.chars().take(TEXT).collect()
    }
}

async fn moves(
    State(site): Shared,
    Path((company, shelf)): Path<(i32, String)>,
    Query(asked): Query<Asked>,
    headers: HeaderMap,
    uri: Uri,
) -> Result<Response, Response> {
    let reader = reader(&site, &headers, &uri).await?;
    let Shelf { menu, model, .. } = site.shelf(&shelf)?.clone();
    let mut ways = site.ways(&reader.who);
    let way = match &asked.show {
        Some(word) => ways.iter().find(|way| way.word == word),
        None => ways.first(),
    };
    let mut deeds = site.conf.deeds.iter();
    let mut place = Place {
        company,
        shelf,
        page: asked.page.unwrap_or(1).clamp(1, PAGES),
        open: asked.open,
        way: *way.ok_or_else(nothing)?,
        filters: asked.filters(),
        search: asked.search(),
    };
    let (columns, form) = &site.columns[model];
    let columns = site.rights.visible(&reader.who, model, columns);
    let form = site.rights.visible(&reader.who, model, form);
    let names = |of: &[crate::rights::Placed]| of.iter().map(|p| p.name.clone()).collect();
    let wanted = Wanted {
        company,
        menu,
        filters: place.filters.clone(),
        search: place.search.clone(),
        columns: names(&columns),
        // One more says whether there is another page.
        range: ((place.page - 1) * LINES, LINES + 1),
        open: place.open,
        form: names(&form),
        // Whoever may read may see the document, so each reader has some of them.
        buttons: model == MOVE && !site.conf.sees.is_empty()
            || may_fill(&site, &reader, model)
            || deeds.any(|(of, deed)| of == model && site.may_press(&reader.who, model, deed)),
    };
    let found = site.odoo.moves(reader.user, wanted).await;
    let (companies, mut found) = found.map_err(|e| failed(&e))?.ok_or_else(nothing)?;
    let lines = LINES as usize;
    let more = found.listed.rows.len() > lines && place.page < PAGES;
    found.listed.rows.truncate(lines);
    let may = |method: &str| site.may_press(&reader.who, model, method);
    let shows = |button: &Button| Some((button.clone(), site.conf.shows(button)?));
    let sees: Vec<_> = found.buttons.iter().filter_map(shows).collect();
    found
        .buttons
        .retain(|button| site.conf.has(model, button) && may(&button.name));
    // Whoever came from a move that has one sees the first way of one that has none. A
    // list without an open move keeps the way for the next one.
    let electronic = found.open.is_none() || found.electronic;
    ways.retain(|way| way.kind != Kind::Electronic || electronic);
    if !ways.contains(&place.way) {
        place.way = *ways.first().ok_or_else(nothing)?;
    }
    let shown = pages::Moves {
        place: &place,
        shelves: &site.conf.shelves,
        menus: &found.menus,
        companies: &companies,
        listed: &found.listed,
        more,
        open: found.open.as_ref().map(|one| (one, &form[..])),
        card: found
            .form
            .as_ref()
            .zip(place.open)
            .map(|(one, id)| (id, one, &form[..])),
        tabs: &found.tabs,
        buttons: &found.buttons,
        sees: &sees,
        receipt: found.receipt.as_deref(),
        ways: &ways,
        makes: found.makes && may("create"),
        changes: found.changes && may("write"),
    };
    Ok(page(StatusCode::OK, pages::moves(site.theme, &shown)))
}

/// Whether somebody may make records of this model or change them here. Odoo has its say
/// besides.
fn may_fill(site: &Site, reader: &Reader, model: &str) -> bool {
    ["create", "write"]
        .iter()
        .any(|method| site.may_press(&reader.who, model, method))
}

/// Whose form an address is, and where it leads back to. Whoever may not fill it in learns
/// no more than that there is nothing.
fn form_at(
    site: &Site,
    reader: &Reader,
    (company, shelf, id): (i32, String, String),
    asked: &Asked,
) -> Result<(Place, Of), Response> {
    let Shelf { menu, model, .. } = site.shelf(&shelf)?;
    // Not every list has a form here yet.
    let context = od_invoice::menus::makes(menu).ok().flatten();
    let context = context.ok_or_else(nothing)?;
    let (open, context, method) = match &*id {
        "new" => (None, context, "create"),
        id => {
            let id: i32 = id.parse().map_err(|_| nothing())?;
            // A move has the context of its own type, whatever the list.
            let context = if *model == MOVE {
                serde_json::Value::Null
            } else {
                context
            };
            (Some(id), context, "write")
        }
    };
    let of = Of {
        model,
        id: open,
        context,
    };
    if !site.may_press(&reader.who, model, method) {
        return Err(nothing());
    }
    let way = asked.show.as_deref().and_then(pages::way);
    let place = Place {
        company,
        shelf,
        page: asked.page.unwrap_or(1).clamp(1, PAGES),
        open,
        way: way.unwrap_or(WAYS[0]),
        filters: asked.filters(),
        search: asked.search(),
    };
    Ok((place, of))
}

async fn form(
    State(site): Shared,
    Path(at): Path<(i32, String, String)>,
    Query(asked): Query<Asked>,
    headers: HeaderMap,
    uri: Uri,
) -> Result<Response, Response> {
    let reader = reader(&site, &headers, &uri).await?;
    let (place, of) = form_at(&site, &reader, at, &asked)?;
    let model = of.model;
    let back = place.href();
    let opened = site.odoo.form(reader.user, place.company, of, Fills::Opens);
    let opened = opened.await.map_err(|e| failed_at(&e, Some(&back)))?;
    match opened.ok_or_else(nothing)? {
        Filed::Shown(form, problems) => {
            let html = pages::fill(site.theme, &place, model, &form, &problems, None);
            Ok(page(StatusCode::OK, html))
        }
        Filed::Kept(_) => Ok(see(&back)),
    }
}

/// What a page of a form sent.
fn form_of(body: &str) -> Option<form::Sent> {
    let mut fields: BTreeMap<String, String> = serde_urlencoded::from_str(body).ok()?;
    fields.remove("again");
    Some(form::Sent {
        state: fields.remove("state")?,
        button: fields.remove("press"),
        save: fields.remove("save").is_some(),
        wide: fields.remove("wide").is_some(),
        fields,
    })
}

async fn form_sent(
    State(site): Shared,
    Path(at): Path<(i32, String, String)>,
    Query(asked): Query<Asked>,
    headers: HeaderMap,
    uri: Uri,
    body: String,
) -> Result<Response, Response> {
    if !from_here(&headers) {
        return Err(not_from_here());
    }
    let reader = match reader(&site, &headers, &uri).await {
        Ok(reader) => reader,
        // A form may not lead to the provider, and what was written is still in the browser.
        Err(response) if response.status().is_redirection() => {
            let text = "Es wurde nichts gespeichert. Melden Sie sich in einem anderen Fenster an, \
                        gehen Sie hier zurück und senden Sie das Formular noch einmal.";
            return Err(notice(StatusCode::UNAUTHORIZED, "Nicht angemeldet", text));
        }
        Err(response) => return Err(response),
    };
    let (place, of) = form_at(&site, &reader, at, &asked)?;
    let model = of.model;
    let sent = form_of(&body).ok_or_else(nothing)?;
    let unsaved = form::Sent {
        button: None,
        save: false,
        ..sent.clone()
    };
    let filed = site
        .odoo
        .form(reader.user, place.company, of.clone(), Fills::Sent(sent));
    let show = |form: &form::Page, problems: &[form::Problem], told: Option<&str>| {
        let html = pages::fill(site.theme, &place, model, form, problems, told);
        Ok(page(StatusCode::OK, html))
    };
    match filed.await {
        Ok(Some(Filed::Kept(id))) => Ok(see(&Place {
            open: Some(id),
            ..place.clone()
        }
        .href())),
        Ok(Some(Filed::Shown(form, problems))) => show(&form, &problems, None),
        Ok(None) => Err(nothing()),
        // What Odoo refuses can be put right, so the form stays with what was written.
        Err(Failed::Refused(why)) => {
            let again = |sent| {
                let of = of.clone();
                let shown = site
                    .odoo
                    .form(reader.user, place.company, of, Fills::Sent(sent));
                async {
                    match shown.await {
                        Ok(Some(Filed::Shown(form, problems))) => Some((form, problems)),
                        _ => None,
                    }
                }
            };
            if let Some((form, problems)) = again(unsaved.clone()).await {
                return show(&form, &problems, Some(&why));
            }
            // It was one of the changes that Odoo refused, and not to keep them.
            let before = form::Sent {
                fields: BTreeMap::new(),
                ..unsaved
            };
            let Some((form, problems)) = again(before).await else {
                return Err(failed_at(&Failed::Refused(why), Some(&place.href())));
            };
            let why = format!("{why} Ihre letzten Eingaben wurden deshalb nicht übernommen.");
            show(&form, &problems, Some(&why))
        }
        Err(e) => Err(failed_at(&e, Some(&place.href()))),
    }
}

fn not_from_here() -> Response {
    notice(
        StatusCode::FORBIDDEN,
        "Nicht von hier",
        "Das kam nicht von einer Seite dieses Servers.",
    )
}

/// Whether a form was sent from a page of this server. The cookie of the session is
/// not sent with one of another site, but it is with one of a neighbour under the
/// same domain. A browser that does not say where a form is from may only read.
fn from_here(headers: &HeaderMap) -> bool {
    let from = headers.get("sec-fetch-site");
    from.is_some_and(|from| from.as_bytes() == b"same-origin")
}

/// What a form says of the window that a button opened, and nothing if the form is that
/// of a button.
fn sent(form: &str) -> Option<Sent> {
    let mut fields: BTreeMap<String, String> = serde_urlencoded::from_str(form).ok()?;
    let answer = fields.remove("answer");
    if fields.contains_key("steps") {
        fields.remove("again");
        let does = answer;
        return Some(Sent::Wizard { fields, does });
    }
    // Only the boxes that are ticked are sent.
    let boxes = fields.into_keys().map(|name| (name, true.into()));
    answer.map(|_| Sent::Boxes(boxes.collect()))
}

/// A button of a move. Whoever may not press it learns no more than that there is
/// nothing; whether the move has it is Odoo's to say.
async fn press(
    State(site): Shared,
    Path((company, shelf, id, deed)): Path<(i32, String, i32, String)>,
    Query(asked): Query<Asked>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    form: String,
) -> Result<Response, Response> {
    if !from_here(&headers) {
        return Err(not_from_here());
    }
    let way = asked.show.as_deref().and_then(pages::way);
    let place = Place {
        company,
        shelf,
        page: asked.page.unwrap_or(1).clamp(1, PAGES),
        open: Some(id),
        way: way.unwrap_or(WAYS[0]),
        filters: asked.filters(),
        search: asked.search(),
    };
    let back = place.href();
    let to = back.parse().map_err(|_| nothing())?;
    let reader = match reader(&site, &headers, &to).await {
        Ok(reader) => reader,
        // A form may not lead to the provider, but a link may.
        Err(response) if response.status().is_redirection() => {
            let text = "Es wurde nichts geändert. Der Link führt zur Anmeldung.";
            let html = pages::notice("Nicht angemeldet", text, Some(&back));
            return Err(page(StatusCode::UNAUTHORIZED, html));
        }
        Err(response) => return Err(response),
    };
    let model = site.shelf(&place.shelf)?.model;
    let mut deeds = site.conf.deeds.iter();
    let known = deeds.any(|(of, known)| of == model && *known == deed);
    if !known || !site.may_press(&reader.who, model, &deed) {
        return Err(nothing());
    }
    let on = (model, id);
    let done = site.odoo.press(reader.user, company, on, deed, sent(&form));
    let done = done.await;
    let done = done.map_err(|e| failed_at(&e, Some(&back)))?;
    let told =
        |status, title, text: &str| Ok(page(status, pages::notice(title, text, Some(&back))));
    match done.ok_or_else(nothing)? {
        Pressed::Done(None) => Ok(see(&back)),
        Pressed::Done(Some(window)) => {
            let text = format!(
                "Odoo öffnet hier das Fenster „{window}“. Das gibt es auf diesen Seiten noch nicht. \
                 Ob der Beleg gebucht ist, zeigt sein Status."
            );
            told(StatusCode::OK, "Odoo fragt nach", &text)
        }
        Pressed::Asks(question) => {
            let html = pages::question(&question, &uri.to_string(), &back);
            Ok(page(StatusCode::OK, html))
        }
        // Where the lists have it.
        Pressed::Shows(id, kind) => {
            let lists = od_invoice::menus::of_type(&kind).unwrap_or_default();
            let shelf = |list: &String| site.conf.shelves.iter().find(|of| of.menu == *list);
            let to = lists.iter().find_map(shelf).map(|shelf| Place {
                shelf: shelf.key.clone(),
                page: 1,
                open: Some(id),
                filters: None,
                search: String::new(),
                ..place.clone()
            });
            Ok(see(&to.map_or(back, |to| to.href())))
        }
        Pressed::Fills(window, said) => {
            let html = pages::wizard(&window, said.as_deref(), &uri.to_string(), &back);
            Ok(page(StatusCode::OK, html))
        }
        Pressed::Gone => told(
            StatusCode::CONFLICT,
            "Das geht gerade nicht",
            "Der Beleg hat diesen Knopf jetzt nicht. Vielleicht hat ihn jemand geändert.",
        ),
    }
}

#[derive(Deserialize)]
struct AsFile {
    file: Option<u8>,
}

/// Whether the browser asks for what a frame shows.
fn in_a_frame(headers: &HeaderMap) -> bool {
    let to = headers.get("sec-fetch-dest");
    to.is_some_and(|to| to.as_bytes() == b"iframe")
}

/// A name from the database is a name and not a header.
fn file_name(name: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    name.chars()
        .map(|c| if plain(c) { c } else { '_' })
        .collect()
}

async fn document(
    State(site): Shared,
    Path((company, id, word)): Path<(i32, i32, String)>,
    Query(as_file): Query<AsFile>,
    headers: HeaderMap,
    uri: Uri,
) -> Result<Response, Response> {
    let framed = |mut response: Response| {
        let policy = HeaderValue::from_static(DOCUMENT);
        response
            .headers_mut()
            .insert(header::CONTENT_SECURITY_POLICY, policy);
        response
    };
    let reader = match reader(&site, &headers, &uri).await {
        Ok(reader) => reader,
        // The provider's sign-in cannot stand in the half on the right.
        Err(response) if response.status().is_redirection() && in_a_frame(&headers) => {
            return Err(framed(notice(
                StatusCode::UNAUTHORIZED,
                "Nicht angemeldet",
                "Bitte laden Sie die ganze Seite neu, um sich wieder anzumelden.",
            )))
        }
        Err(response) => return Err(framed(response)),
    };
    let way =
        pages::way(&word).filter(|way| site.rights.may(&reader.who, way.kind.model(), way.needs()));
    let way = way.ok_or_else(|| framed(nothing()))?;
    if as_file.file.is_some() && way.kind != Kind::Electronic {
        let printed = site.odoo.printed(reader.user, company, id, way.kind).await;
        let printed = printed.map_err(|e| framed(failed(&e)))?;
        let printed = printed.ok_or_else(|| framed(nothing()))?;
        // The browser shows it, and prints or keeps it by its name.
        let headers = [
            (header::CONTENT_TYPE, "application/pdf".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{}\"", file_name(&printed.name)),
            ),
        ];
        return Ok((headers, printed.content).into_response());
    }
    let found = site.odoo.document(reader.user, company, id, way.kind).await;
    let found = found.map_err(|e| framed(failed(&e)))?;
    let Some(found) = found else {
        return Err(framed(match way.kind {
            Kind::Electronic => notice(
                StatusCode::NOT_FOUND,
                "Keine E-Rechnung",
                "Zu diesem Beleg gibt es keine E-Rechnung.",
            ),
            _ => nothing(),
        }));
    };
    if way.kind != Kind::Electronic {
        return Ok(framed(Html(found.content).into_response()));
    }
    if as_file.file.is_none() {
        let html = pages::electronic(&found, uri.path());
        return Ok(framed(page(StatusCode::OK, html)));
    }
    let name = file_name(&found.name);
    let kept = format!("attachment; filename=\"{name}\"");
    let kind = "application/xml; charset=utf-8".to_owned();
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_DISPOSITION, kept),
    ];
    Ok(framed((headers, found.content).into_response()))
}

const CSS: &str = "text/css; charset=utf-8";
/// A browser has a sheet for some pages, and soon the one of a new version.
const STAYS: &str = "public, max-age=600";
const PAPER: &str = include_str!("../assets/document.css");

fn styles(sheet: &'static str) -> Response {
    let headers = [(header::CONTENT_TYPE, CSS), (header::CACHE_CONTROL, STAYS)];
    (headers, sheet).into_response()
}

async fn sheet(Path(name): Path<String>) -> Response {
    let sheet = match &*name {
        "themes.css" => a2ui_theme::THEMES_CSS,
        "zones.css" => a2ui_layout::ZONES_CSS,
        "pages.css" => include_str!("../assets/pages.css"),
        "document.css" => PAPER,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    styles(sheet)
}

/// Odoo's server makes its styles of the sources of all addons. That is not here:
/// what stands for them has the few classes that the documents use.
async fn asset(Path(path): Path<String>) -> Response {
    match path.ends_with(".css") {
        true => styles(PAPER),
        false => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An invoice with many lines is longer than an address may be.
    #[test]
    fn a_long_form_is_read_whole() {
        let state = "a b".repeat(40_000);
        let body = format!("state={}&save=1&ref=%C3%A9+1&again=", "a+b".repeat(40_000));
        let sent = form_of(&body).expect("it is a form");
        assert_eq!(sent.state, state);
        assert!(sent.save && sent.button.is_none());
        let fields: Vec<_> = sent.fields.into_iter().collect();
        assert_eq!(fields, [("ref".to_owned(), "é 1".to_owned())]);
        assert!(form_of("save=1").is_none());
    }

    /// A button sends nothing, and an answer says that it is one.
    #[test]
    fn an_answer_is_told_from_a_button() {
        assert_eq!(sent(""), None);
        assert_eq!(sent("force_post=on"), None);
        assert_eq!(sent("answer="), Some(Sent::Boxes(Vec::new())));
        let ticked = vec![("ignore_abnormal_amount".to_owned(), true.into())];
        let ticked = Some(Sent::Boxes(ticked));
        assert_eq!(sent("ignore_abnormal_amount=on&answer="), ticked);
    }

    #[test]
    fn a_window_that_is_filled_in_is_sent_as_a_whole() {
        let fields = [("steps", "[]"), ("communication", "R\u{e4}te & mehr")];
        let fields = fields.map(|(name, value)| (name.to_owned(), value.to_owned()));
        let fields = BTreeMap::from(fields);
        let form = "steps=%5B%5D&communication=R%C3%A4te+%26+mehr";
        for (button, does) in [
            ("answer=refund_moves", Some("refund_moves")),
            ("again=", None),
        ] {
            let fields = fields.clone();
            let expected = Some(Sent::Wizard {
                fields,
                does: does.map(str::to_owned),
            });
            assert_eq!(sent(&format!("{form}&{button}")), expected);
        }
    }
}
