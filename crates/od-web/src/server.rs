//! The addresses, and who may ask for them.

use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::map_response;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use od_invoice::read::Kind;
use ogar_auth::user::AuthenticatedUser;
use serde::Deserialize;
use web_login::{routes_with, urlencode, Admit, Login, OidcHttp};

use crate::odoo::{Failed, Odoo, Wanted};
use crate::pages::{self, Conf, Place, Way, WAYS};
use crate::rights::{Rights, READ};
use crate::settings::Settings;

/// How many moves a page of the list has.
const LINES: u32 = 30;
/// The last page there is.
const PAGES: u32 = 100_000;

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
    let mut fields = conf.list.clone();
    fields.extend(conf.form.iter().cloned());
    let rights = Rights::new(settings.roles, &fields)?;
    let login = Login::new(settings.login, http).map_err(|e| e.to_string())?;
    let login = Arc::new(login);
    let site = Arc::new(Site {
        odoo: Odoo::new(settings.database, settings.filestore),
        login: Arc::clone(&login),
        rights,
        conf,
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
    Ok(Router::new()
        .route("/", get(home))
        .route("/moves/:company/:shelf", get(moves))
        .route("/documents/:company/:id/:way", get(document))
        .with_state(site)
        .merge(routes_with(login, admit))
        .layer(map_response(unstored))
        .route("/health", get(|| async { "ok\n" }))
        .route("/static/:name", get(sheet))
        // Odoo's documents ask for the styles that Odoo's server has.
        .route("/web/assets/*path", get(asset))
        .layer(map_response(plain)))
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
        let user = user.filter(|_| site.rights.may(&who, READ));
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
    page(status, pages::notice(title, text))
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
}

async fn moves(
    State(site): Shared,
    Path((company, shelf)): Path<(i32, String)>,
    Query(asked): Query<Asked>,
    headers: HeaderMap,
    uri: Uri,
) -> Result<Response, Response> {
    let reader = reader(&site, &headers, &uri).await?;
    let known = site.conf.shelves.iter().find(|known| known.key == shelf);
    let types = &known.ok_or_else(nothing)?.types;
    let ways: Vec<Way> = WAYS
        .into_iter()
        .filter(|way| site.rights.may(&reader.who, way.needs()))
        .collect();
    let way = match &asked.show {
        Some(word) => ways.iter().find(|way| way.word == word),
        None => ways.first(),
    };
    let place = Place {
        company,
        shelf,
        page: asked.page.unwrap_or(1).clamp(1, PAGES),
        open: asked.open,
        way: *way.ok_or_else(nothing)?,
    };
    let columns = site.rights.visible(&reader.who, &site.conf.list);
    let form = site.rights.visible(&reader.who, &site.conf.form);
    let names = |of: &[crate::rights::Placed]| of.iter().map(|p| p.name.clone()).collect();
    let wanted = Wanted {
        company,
        domain: serde_json::json!([{ "tuple": ["move_type", "in", types] }]),
        columns: names(&columns),
        offset: (place.page - 1) * LINES,
        // One more says whether there is another page.
        limit: LINES + 1,
        open: place.open,
        form: names(&form),
    };
    let found = site.odoo.moves(reader.user, wanted).await;
    let mut found = found.map_err(|e| failed(&e))?.ok_or_else(nothing)?;
    let lines = LINES as usize;
    let more = found.listed.rows.len() > lines && place.page < PAGES;
    found.listed.rows.truncate(lines);
    let shown = pages::Moves {
        place: &place,
        shelves: &site.conf.shelves,
        companies: &found.companies,
        listed: &found.listed,
        more,
        open: found.open.as_ref().map(|one| (one, &form[..])),
        ways: &ways,
    };
    Ok(page(StatusCode::OK, pages::moves(site.theme, &shown)))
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
    let way = pages::way(&word).filter(|way| site.rights.may(&reader.who, way.needs()));
    let way = way.ok_or_else(|| framed(nothing()))?;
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
    // A name from the database is a name and not a header.
    let name: String = found
        .name
        .chars()
        .map(|c| match c {
            c if c.is_ascii_alphanumeric() || "._-".contains(c) => c,
            _ => '_',
        })
        .collect();
    let kept = format!("attachment; filename=\"{name}\"");
    let kind = "application/xml; charset=utf-8".to_owned();
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_DISPOSITION, kept),
    ];
    Ok(framed((headers, found.content).into_response()))
}

const CSS: &str = "text/css; charset=utf-8";
const PAPER: &str = include_str!("../assets/document.css");

async fn sheet(Path(name): Path<String>) -> Response {
    let sheet = match &*name {
        "themes.css" => a2ui_theme::THEMES_CSS,
        "zones.css" => a2ui_layout::ZONES_CSS,
        "pages.css" => include_str!("../assets/pages.css"),
        "document.css" => PAPER,
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    ([(header::CONTENT_TYPE, CSS)], sheet).into_response()
}

/// Odoo's server makes its styles of the sources of all addons. That is not here:
/// what stands for them has the few classes that the documents use.
async fn asset(Path(path): Path<String>) -> Response {
    match path.ends_with(".css") {
        true => ([(header::CONTENT_TYPE, CSS)], PAPER).into_response(),
        false => StatusCode::NOT_FOUND.into_response(),
    }
}
