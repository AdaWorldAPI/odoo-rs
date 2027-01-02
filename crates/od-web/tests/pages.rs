//! The pages from outside: the sign-in, who may see what, and with
//! `OD_WEB_TEST_DATABASE` what is in them.

mod support;

use axum::http::{header, StatusCode};
use support::Site;

/// Nobody listens there.
const NOWHERE: &str = "host=127.0.0.1 port=1 user=odoo dbname=none connect_timeout=1";
const PAGES: [&str; 6] = [
    "/",
    "/moves/1/customers?page=2&open=3",
    "/documents/1/3/invoice",
    "/documents/1/3/electronic?file=1",
    "/documents/1/3/invoice?file=1",
    "/documents/1/3/receipt?file=1",
];

#[tokio::test]
async fn nobody_sees_a_page_without_a_sign_in() {
    let site = Site::new(NOWHERE, "books=2");
    for uri in PAGES {
        for cookie in ["", "__Host-odoo_web_sid=v1.nonsense"] {
            let answer = site.get(uri, cookie).await;
            assert_eq!(answer.status, StatusCode::SEE_OTHER, "{uri}");
            let to = format!("/auth/login?return_to={}", web_login::urlencode(uri));
            assert_eq!(answer.header(header::LOCATION), to);
            assert_eq!(answer.header(header::CACHE_CONTROL), "no-store");
        }
    }
    // The sign-in is not for a frame.
    let framed = site.get_for(PAGES[2], "", "iframe").await;
    assert_eq!(framed.status, StatusCode::UNAUTHORIZED);
    let policy = framed.header(header::CONTENT_SECURITY_POLICY);
    assert!(policy.contains("frame-ancestors 'self'"), "{policy}");
    // It is ready although the database is away.
    let mut health = site.get("/health", "").await;
    for _ in 0..100 {
        if health.status == StatusCode::OK {
            break;
        }
        assert_eq!(health.status, StatusCode::SERVICE_UNAVAILABLE);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        health = site.get("/health", "").await;
    }
    assert_eq!((health.status, &*health.body), (StatusCode::OK, "ok\n"));
    for sheet in ["themes", "zones", "pages", "document"] {
        let answer = site.get(&format!("/static/{sheet}.css"), "").await;
        assert_eq!(answer.status, StatusCode::OK);
        assert!(answer.header(header::CONTENT_TYPE).starts_with("text/css"));
        assert_eq!(answer.header(header::CACHE_CONTROL), "public, max-age=600");
    }
    let none = site.get("/static/..%2FCargo.toml", "").await;
    assert_eq!(none.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_role_that_is_not_named_gets_no_session() {
    let site = Site::new(NOWHERE, "books=2, 88/audit=3");
    // The provider has the roles for organization 77.
    for roles in [&[][..], &["other"], &["audit"]] {
        let done = site.sign_in(roles, "/").await;
        assert_eq!(done.status, StatusCode::FORBIDDEN, "{roles:?}");
        let set = done.headers.get_all(header::SET_COOKIE).iter();
        assert!(!set
            .map(|v| v.to_str().unwrap())
            .any(|v| v.contains("_sid=v1")));
    }
}

#[tokio::test]
async fn whoever_signed_in_is_back_where_they_were_going() {
    let site = Site::new(NOWHERE, "books=2");
    let to = "/moves/1/customers?page=2&open=3";
    let done = site.sign_in(&["books"], to).await;
    assert_eq!(done.status, StatusCode::SEE_OTHER);
    assert_eq!(done.header(header::LOCATION), to);

    let session = site.session(&["books"]).await;
    // They are let in, and only then the database is asked.
    for uri in PAGES {
        let answer = site.get(uri, &session).await;
        assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE, "{uri}");
        assert!(!answer.body.contains("127.0.0.1"), "{}", answer.body);
    }
    for uri in ["/moves/1/nonsense", "/documents/1/3/post"] {
        let answer = site.get(uri, &session).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
    }
    let page = site.get(PAGES[1], &session).await;
    let policy = page.header(header::CONTENT_SECURITY_POLICY);
    assert!(policy.contains("default-src 'none'") && policy.contains("frame-ancestors 'none'"));
    let document = site.get(PAGES[2], &session).await;
    let policy = document.header(header::CONTENT_SECURITY_POLICY);
    assert!(policy.contains("sandbox") && !policy.contains("allow-scripts"));
}

/// Only who may act gets as far as the database, and only from a page of here.
#[tokio::test]
async fn a_button_is_for_those_who_may_act() {
    const POST: &str = "/moves/1/customers/3/action_post?page=2&show=proforma";
    let site = Site::new(NOWHERE, "books=2+act, audit=2");
    let (acts, reads) = (
        site.session(&["books"]).await,
        site.session(&["audit"]).await,
    );
    let status = |uri: &'static str, cookie: String, from: &'static str| {
        let site = &site;
        async move { site.post(uri, &cookie, from).await.status }
    };
    let away = StatusCode::SERVICE_UNAVAILABLE;
    assert_eq!(status(POST, acts.clone(), "same-origin").await, away);
    for from in ["cross-site", "same-site", "none", ""] {
        assert_eq!(
            status(POST, acts.clone(), from).await,
            StatusCode::FORBIDDEN
        );
    }
    assert_eq!(
        status(POST, reads, "same-origin").await,
        StatusCode::NOT_FOUND
    );
    for uri in [
        "/moves/1/customers/3/unlink",
        "/moves/1/customers/3/_post",
        // A button is one of the form that the list leads to.
        "/moves/1/customers/3/mark_as_sent",
        "/moves/1/customer-payments/3/button_draft",
        "/moves/1/customer-contacts/3/action_post",
        "/moves/1/nonsense/3/action_post",
    ] {
        let answer = status(uri, acts.clone(), "same-origin").await;
        assert_eq!(answer, StatusCode::NOT_FOUND, "{uri}");
    }
    let of_payment = "/moves/1/supplier-payments/3/mark_as_sent";
    assert_eq!(status(of_payment, acts.clone(), "same-origin").await, away);
    let asked = site.get(POST, &acts).await;
    assert_eq!(asked.status, StatusCode::METHOD_NOT_ALLOWED);
    // Without a session nothing is done, and the way back is a link: a form must
    // not lead to the provider.
    let answer = site.post(POST, "", "same-origin").await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
    let back = "/moves/1/customers?page=2&amp;open=3&amp;show=proforma#m3";
    assert!(answer.body.contains(back), "{}", answer.body);
}

/// The form of a move is there for who may act, and takes only what a page of here sends.
#[tokio::test]
async fn a_form_is_for_those_who_may_act() {
    let site = Site::new(NOWHERE, "books=2+act, audit=2");
    let acts = site.session(&["books"]).await;
    let reads = site.session(&["audit"]).await;
    let sent = || "state=%7B%7D&save=1".to_owned();
    for uri in [
        "/forms/1/customers/new?page=2",
        "/forms/1/customers/3",
        "/forms/1/supplier-payments/new",
        "/forms/1/supplier-payments/3",
        "/forms/1/customer-contacts/new",
        "/forms/1/customer-contacts/3",
        "/forms/1/customer-products/new",
        "/forms/1/customer-products/2",
    ] {
        let away = StatusCode::SERVICE_UNAVAILABLE;
        assert_eq!(site.get(uri, &acts).await.status, away, "{uri}");
        assert_eq!(site.get(uri, &reads).await.status, StatusCode::NOT_FOUND);
        let here = "same-origin";
        assert_eq!(site.send(uri, &acts, here, sent()).await.status, away);
        let refused = site.send(uri, &reads, here, sent()).await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND, "{uri}");
        for from in ["cross-site", "same-site", "none", ""] {
            let answer = site.send(uri, &acts, from, sent()).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{uri} {from}");
        }
        // What was written is not lost to a page of the provider.
        let answer = site.send(uri, "", here, sent()).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{uri}");
        // One without what the page held is none.
        let answer = site.post(uri, &acts, here).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
    }
    for uri in [
        "/forms/1/nonsense/new",
        "/forms/1/customers/x",
        // A variant is made by its product.
        "/forms/1/customer-variants/new",
    ] {
        let answer = site.get(uri, &acts).await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

/// A payment and a contact stand on the right as Odoo's form has them, and have no document.
#[tokio::test]
async fn what_is_no_move_is_shown_as_its_form() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let site = Site::new(&database, "books=2+act, audit=2");
    let acts = site.session(&["books"]).await;
    let reads = site.session(&["audit"]).await;
    for (shelf, label) in [
        ("customer-payments", "payment_type"),
        ("customer-contacts", "company_type"),
    ] {
        let uri = format!("/moves/1/{shelf}");
        let list = site.get(&uri, &acts).await;
        assert_eq!(list.status, StatusCode::OK, "{}", list.body);
        assert!(!list.body.contains("class=\"preview card\""), "{shelf}");
        let (_, first) = list.body.split_once("<tr id=\"m").expect("a line");
        let id = first.split('"').next().unwrap();
        let mut buttons = Vec::new();
        for session in [&acts, &reads] {
            let page = site.get(&format!("{uri}?open={id}"), session).await;
            assert_eq!(page.status, StatusCode::OK, "{}", page.body);
            assert!(page.body.contains("class=\"preview card\""), "{label}");
            assert!(page.body.contains("fieldview-value"), "{}", page.body);
            assert!(!page.body.contains("<iframe"), "{shelf}");
            // Both are made and changed here, by who may act.
            let fills = session == &acts;
            let to = [
                format!("/forms/1/{shelf}/new"),
                format!("/forms/1/{shelf}/{id}"),
            ];
            for to in to {
                assert_eq!(page.body.contains(&to), fills, "{to}");
            }
            buttons.push(page.body.matches("<form method=\"post\"").count());
        }
        // Who only reads has none, and only a payment has some that the pages offer.
        assert_eq!(buttons[1], 0, "{shelf}");
        assert_eq!(buttons[0] > 0, shelf == "customer-payments", "{buttons:?}");
    }
}

/// A text that a template wrote, read once from the left.
fn plain(text: &str) -> String {
    const WRITTEN: [(&str, char); 10] = [
        ("&quot;", '"'),
        ("&#34;", '"'),
        ("&#x27;", '\''),
        ("&#39;", '\''),
        ("&lt;", '<'),
        ("&#60;", '<'),
        ("&gt;", '>'),
        ("&#62;", '>'),
        ("&amp;", '&'),
        ("&#38;", '&'),
    ];
    let (mut left, mut all) = (text, String::new());
    while let Some(at) = left.find('&') {
        all.push_str(&left[..at]);
        left = &left[at..];
        let of = WRITTEN.iter().find(|(from, _)| left.starts_with(from));
        let (from, to) = of.expect("one of those that are written");
        all.push(*to);
        left = &left[from.len()..];
    }
    all + left
}

#[test]
fn what_a_template_wrote_is_read_again() {
    use askama::Template;
    #[derive(Template)]
    #[template(source = "{{ text }}", ext = "html")]
    struct Of<'a> {
        text: &'a str,
    }
    let text = r#"{"a": "b & c's <d> &amp; &lt;"}"#;
    assert_eq!(plain(&Of { text }.render().unwrap()), text);
}

/// What a page's form holds, and the names of its fields.
fn held(page: &str) -> (String, Vec<&str>) {
    let (_, state) = page.split_once("name=\"state\" value=\"").expect("a form");
    let state = state.split('"').next().unwrap();
    let names = page.split(" name=\"").skip(1);
    (
        plain(state),
        names.filter_map(|name| name.split('"').next()).collect(),
    )
}

/// A new invoice comes to what its line says, and nothing is kept before it is whole.
#[tokio::test]
async fn a_new_invoice_is_worked_out_before_it_is_kept() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    const NEW: &str = "/forms/1/customers/new?page=1&show=invoice";
    let site: &'static Site = Box::leak(Box::new(Site::new(&database, "books=2+act")));
    let session = site.session(&["books"]).await;
    let list = site.get("/moves/1/customers", &session).await;
    assert!(
        list.body.contains("/forms/1/customers/new?"),
        "{}",
        list.body
    );
    let page = site.get(NEW, &session).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let send = |body: String| site.send(NEW, &session, "same-origin", body);
    let (state, _) = held(&page.body);
    let state = web_login::urlencode(&state);
    let page = send(format!("state={state}&press=add%3Ainvoice_line_ids%3A")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let (state, names) = held(&page.body);
    let price = names.iter().find(|name| name.ends_with(".price_unit"));
    let price = price.expect("a line has a price");
    let state = web_login::urlencode(&state);
    let page = send(format!("state={state}&{price}=1234.5")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert!(page.body.contains("1.234,50"), "{}", page.body);
    // With something that is no number it is not kept, and the page says so.
    let (state, _) = held(&page.body);
    let state = web_login::urlencode(&state);
    let quantity = price.replace("price_unit", "quantity");
    let page = send(format!("state={state}&{quantity}=two&save=1")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert!(page.body.contains("role=\"alert\""), "{}", page.body);
    assert!(page.body.contains("1.234,50"), "{}", page.body);
    // What a page cannot have sent is refused, and is no more than that.
    let page = send("state=nonsense".to_owned()).await;
    assert!(!page.status.is_success(), "{}", page.status);
    assert!(!page.body.contains("panicked"), "{}", page.body);
}

/// A new contact is filled in as Odoo's client does it, and what Odoo refuses is not kept.
#[tokio::test]
async fn a_new_contact_is_filled_in_and_checked() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    const NEW: &str = "/forms/1/customer-contacts/new";
    let site: &'static Site = Box::leak(Box::new(Site::new(&database, "books=2+act")));
    let session = site.session(&["books"]).await;
    let page = site.get(NEW, &session).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let send = |body: String| site.send(NEW, &session, "same-origin", body);
    let (state, _) = held(&page.body);
    let state = web_login::urlencode(&state);
    // Letters that several countries have are asked about, with the one that they are of first.
    let page = send(format!("state={state}&country_id=AT")).await;
    let (_, offered) = page
        .body
        .split_once("name=\"country_id.id\"")
        .expect("it asks");
    let first = offered.split("<option ").nth(2);
    assert!(first.is_some_and(|first| plain(first).contains("Österreich")));
    // The country says how its telephone numbers are written, and which parts it has.
    let filled = "name=Muster&country_id=%C3%96sterreich&phone=01+5344050";
    let filled = format!("{filled}&press=add%3Achild_ids%3A");
    let page = send(format!("state={state}&{filled}")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    for told in ["Österreich", "+43 1 5344050", "Tirol"] {
        assert!(plain(&page.body).contains(told), "{told}: {}", page.body);
    }
    let (state, names) = held(&page.body);
    let child = names.iter().find(|name| name.ends_with(".name"));
    let child = child.expect("an address has a name");
    // The part of a country is looked for by its name, also below the contact.
    // One that is no person has an address of its own, here of no country: all have too many
    // parts for a list.
    let (part, kind) = (
        child.replace(".name", ".state_id"),
        child.replace(".name", ".type"),
    );
    let country = child.replace(".name", ".country_id");
    let sent = web_login::urlencode(&state);
    let page = send(format!("state={sent}&{kind}=delivery")).await;
    let (state, _) = held(&page.body);
    let sent = web_login::urlencode(&state);
    let page = send(format!("state={sent}&{country}=")).await;
    let (state, names) = held(&page.body);
    assert!(names.contains(&&*part), "{names:?}");
    let sent = web_login::urlencode(&state);
    let page = send(format!("state={sent}&{part}=Nowhere")).await;
    assert!(page.body.contains("role=\"alert\""), "{}", page.body);
    let page = send(format!("state={sent}&{part}=Tirol+%28AT%29")).await;
    assert!(!page.body.contains("role=\"alert\""), "{}", page.body);
    let (_, below) = page.body.split_once(&format!("name=\"{part}\"")).unwrap();
    let below = below.split("</td>").next().unwrap();
    // It says the country, which has few enough for a list.
    assert!(below.contains("selected>Tirol"), "{below}");
    let (state, _) = held(&page.body);
    let state = web_login::urlencode(&state);
    // The last digit of the number is wrong.
    let filled = format!("{child}=Lager&vat=ATU12345676&save=1");
    let page = send(format!("state={state}&{filled}")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert!(page.body.contains("role=\"alert\""), "{}", page.body);
    for told in ["ATU12345676", "Lager", "Muster"] {
        assert!(page.body.contains(told), "{told}: {}", page.body);
    }
}

/// A new product is filled in, with a price of its own for a time. What the time is, is said
/// on the clock of the user, and Odoo refuses one that ends before it begins.
#[tokio::test]
async fn a_new_product_is_filled_in_and_checked() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    const NEW: &str = "/forms/1/customer-products/new";
    let site: &'static Site = Box::leak(Box::new(Site::new(&database, "books=2+act")));
    let session = site.session(&["books"]).await;
    let page = site.get(NEW, &session).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let (state, names) = held(&page.body);
    for name in ["name", "sale_ok", "type", "list_price", "barcode"] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    // The first tab is open.
    let (above, _) = page.body.split_once("name=\"list_price\"").unwrap();
    assert!(!above.contains("<details class=\"lines\""), "{above}");
    let send = |body: String| site.send(NEW, &session, "same-origin", body);
    let filled = "name=Kanne&sale_ok.is=&sale_ok=on&list_price=12%2C5";
    let filled = format!("{filled}&press=add%3Apricelist_rule_ids%3A");
    let sent = web_login::urlencode(&state);
    let page = send(format!("state={sent}&{filled}")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let (state, names) = held(&page.body);
    let (start, end) = (
        names.iter().find(|name| name.ends_with(".date_start")),
        names.iter().find(|name| name.ends_with(".date_end")),
    );
    let (start, end) = (start.expect("a start"), end.expect("an end"));
    assert!(page.body.contains("datetime-local"), "{}", page.body);
    let sent = web_login::urlencode(&state);
    let begins = format!("{start}=2027-07-01T08%3A30");
    let page = send(format!("state={sent}&{begins}")).await;
    assert!(page.body.contains("2027-07-01T08:30"), "{}", page.body);
    let (state, _) = held(&page.body);
    let sent = web_login::urlencode(&state);
    let page = send(format!("state={sent}&{end}=2027-06-01T08%3A30&save=1")).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    assert!(page.body.contains("role=\"alert\""), "{}", page.body);
    assert!(page.body.contains("Kanne"), "{}", page.body);
}

/// Odoo has an electronic invoice for a move that is posted, and a draft has no number
/// to name its file after.
#[tokio::test]
async fn an_electronic_invoice_is_offered_where_there_is_one() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    // Its connections cannot be closed from a test that is asynchronous.
    let site: &'static Site = Box::leak(Box::new(Site::new(&database, "books=2")));
    let session = site.session(&["books"]).await;
    let list = site.get("/moves/1/customers", &session).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    let lines = list.body.split("<tr id=\"m").skip(1).map(|line| {
        let id = line.split('"').next().unwrap().to_owned();
        (
            id,
            line.split("</tr>").next().unwrap().contains(">Entwurf<"),
        )
    });
    // Nothing is open, so the way stays chosen for what is opened next.
    let chosen = "/moves/1/customers?show=electronic";
    let page = site.get(chosen, &session).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let next = page.body.split("href=\"").skip(1);
    let next: Vec<&str> = next
        .filter_map(|link| link.split('"').next())
        .filter(|link| link.starts_with("/moves/"))
        .collect();
    for what in ["open=", "filter="] {
        assert!(next.iter().any(|link| link.contains(what)), "{what}");
    }
    assert!(
        next.iter().all(|link| link.contains("show=electronic")),
        "{next:?}"
    );
    let (mut offered, mut drafts) = (0, 0);
    for (id, draft) in lines {
        let open = format!("/moves/1/customers?open={id}&show=electronic");
        let page = site.get(&open, &session).await;
        assert_eq!(page.status, StatusCode::OK, "{id}: {}", page.body);
        let has = page.body.contains("E-Rechnung</a>");
        let shows = page
            .body
            .contains(&format!("src=\"/documents/1/{id}/electronic\""));
        assert_eq!(has, shows, "{id}");
        assert!(!(draft && has), "{id} is a draft");
        let file = site
            .get(&format!("/documents/1/{id}/electronic"), &session)
            .await;
        let wanted = match has {
            true => StatusCode::OK,
            false => StatusCode::NOT_FOUND,
        };
        assert_eq!(file.status, wanted, "{id}: {}", file.body);
        offered += usize::from(has);
        drafts += usize::from(draft);
    }
    assert!(offered > 0 && drafts > 0, "{offered} {drafts}");
}

/// The buttons that only show the document are there for a reader too, when Odoo's form
/// has them: a draft has none. The PDF is the document's whether it has them or not.
#[tokio::test]
async fn whoever_reads_may_print_what_is_posted() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let site: &'static Site = Box::leak(Box::new(Site::new(&database, "books=2")));
    let session = site.session(&["books"]).await;
    let list = site.get("/moves/1/customers", &session).await;
    assert_eq!(list.status, StatusCode::OK, "{}", list.body);
    let mut of_each = [0, 0];
    for line in list.body.split("<tr id=\"m").skip(1) {
        let line = line.split("</tr>").next().unwrap();
        let id = line.split('"').next().unwrap();
        let draft = line.contains(">Entwurf<");
        if of_each[usize::from(draft)] == 2 {
            continue;
        }
        of_each[usize::from(draft)] += 1;
        let page = site
            .get(&format!("/moves/1/customers?open={id}"), &session)
            .await;
        assert_eq!(page.status, StatusCode::OK, "{id}: {}", page.body);
        assert!(
            !page.body.contains("<form method=\"post\""),
            "it reads only"
        );
        let document = format!("/documents/1/{id}/invoice");
        for (to, name) in [("?file=1", "Drucken"), ("", "Vorschau")] {
            let link = page.body.split("<a ").find(|a| {
                a.contains(&format!(">{name}</a>")) && a.contains(&format!("\"{document}{to}\""))
            });
            assert_eq!(link.is_some(), !draft, "{id} {name}");
        }
        let printed = site.get(&format!("{document}?file=1"), &session).await;
        assert_eq!(printed.status, StatusCode::OK, "{id}: {}", printed.body);
        assert_eq!(printed.header(header::CONTENT_TYPE), "application/pdf");
        assert!(printed.body.starts_with("%PDF"));
        let name = printed.header(header::CONTENT_DISPOSITION);
        assert!(
            name.starts_with("inline; filename=\"") && name.ends_with(".pdf\""),
            "{name}"
        );
    }
    assert!(of_each[0] > 0 && of_each[1] > 0, "{of_each:?}");
    // The reader's company has no such move.
    let none = site
        .get("/documents/1/2147483647/invoice?file=1", &session)
        .await;
    assert_eq!(none.status, StatusCode::NOT_FOUND);
}

/// A payment has a button for its receipt, as Odoo's menu to print has, which names the
/// invoice that was paid. A move of the same number has none.
#[tokio::test(flavor = "multi_thread")]
async fn a_payment_has_its_receipt() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let paid = "SELECT p.id, i.name FROM account_payment p
                  JOIN account_move__account_payment l ON l.payment_id = p.id
                  JOIN account_move i ON i.id = l.invoice_id
                 WHERE p.company_id = 1 AND p.partner_type = 'customer' ORDER BY p.id LIMIT 1";
    let (id, invoice): (i32, String) = {
        let database = database.clone();
        let asked = move || {
            let mut client = postgres::Client::connect(&database, postgres::NoTls).unwrap();
            let row = client.query_one(paid, &[]).unwrap();
            (row.get(0), row.get(1))
        };
        tokio::task::spawn_blocking(asked).await.unwrap()
    };
    let site = Site::new(&database, "books=2");
    let session = site.session(&["books"]).await;
    let page = format!("/moves/1/customer-payments?open={id}");
    let page = site.get(&page, &session).await;
    assert_eq!(page.status, StatusCode::OK, "{}", page.body);
    let receipt = format!("/documents/1/{id}/receipt");
    let link = format!("<a href=\"{receipt}?file=1\"");
    assert!(page.body.contains(&link), "{}", page.body);
    let shown = site.get(&receipt, &session).await;
    assert_eq!(shown.status, StatusCode::OK, "{}", shown.body);
    assert!(shown.body.contains(&invoice), "{invoice}: {}", shown.body);
    let printed = site.get(&format!("{receipt}?file=1"), &session).await;
    assert_eq!(printed.status, StatusCode::OK, "{}", printed.body);
    assert!(printed.body.starts_with("%PDF"));
    let none = site.get("/documents/1/2147483647/receipt", &session).await;
    assert_eq!(none.status, StatusCode::NOT_FOUND);
    let moves = site.get("/moves/1/customers?open=1", &session).await;
    assert!(!moves.body.contains("/receipt"), "{}", moves.body);
}

/// What could pay an invoice stands below its lines. Once added it is a payment of it, and
/// undone it is offered again.
#[test]
fn a_payment_is_added_and_undone_below_the_lines() {
    use od_invoice::lines::{can_match, Match};
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let asked = move || {
        let mut client = postgres::Client::connect(&database, postgres::NoTls).unwrap();
        let mut tx = client.transaction().unwrap();
        let open = "SELECT DISTINCT i.move_id FROM account_move_line i
                      JOIN account_move_line c USING (account_id, partner_id, company_id, parent_state)
                      JOIN account_move m ON m.id = i.move_id AND m.move_type = 'out_invoice'
                     WHERE m.company_id = 1 AND m.state = 'posted' AND NOT i.reconciled
                       AND m.payment_state IN ('not_paid', 'partial') AND NOT c.reconciled
                       AND i.balance > 0 AND c.balance < 0 ORDER BY 1 LIMIT 1";
        let id: i32 = tx.query_one(open, &[]).unwrap().get(0);
        let below = |tx: &mut postgres::Transaction<'_>| {
            let mut page = opened(tx, INVOICES, id);
            let tab = page.tabs.swap_remove(0);
            let paid = tab.totals.into_iter().filter_map(|total| total.paid);
            let partials: Vec<i32> = paid.map(|paid| paid.partial).collect();
            let offers = tab.outstanding.map_or(Vec::new(), |all| all.lines);
            (partials, offers)
        };
        let (before, offers) = below(&mut tx);
        let item = offers[0].item;
        assert!(offers
            .iter()
            .all(|one| !one.name.is_empty() && one.opens.is_some()));
        let has = |tx: &mut postgres::Transaction<'_>, what| {
            can_match(tx, reader(), 1, id, what).unwrap()
        };
        assert!(has(&mut tx, Match::Add(item)));
        assert!(!has(&mut tx, Match::Add(i32::MAX)) && !has(&mut tx, Match::Undo(i32::MAX)));
        let does = |tx: &mut postgres::Transaction<'_>, what| {
            let action = od_invoice::Action::Match { id, what };
            od_invoice::perform(tx, reader(), &action).unwrap();
        };
        does(&mut tx, Match::Add(item));
        let (after, left) = below(&mut tx);
        let new: Vec<&i32> = after.iter().filter(|one| !before.contains(one)).collect();
        assert_eq!(new.len(), 1, "{before:?} {after:?}");
        assert!(!has(&mut tx, Match::Add(item)) || left.iter().any(|one| one.item == item));
        assert!(has(&mut tx, Match::Undo(*new[0])));
        does(&mut tx, Match::Undo(*new[0]));
        assert_eq!(below(&mut tx), (before, offers));
    };
    od_invoice::with_stack(asked).unwrap();
}

/// Two lists of Odoo's menu.
const INVOICES: &str = "account.menu_action_move_out_invoice_type";
const BILLS: &str = "account.menu_action_move_in_invoice_type";

/// Odoo keeps the files of a move in its filestore, which need not be here. A move that
/// has some is shown all the same, and has the electronic invoice that it had.
#[test]
fn a_move_with_files_is_shown_without_reading_them() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let asked = move || {
        let mut client = postgres::Client::connect(&database, postgres::NoTls).unwrap();
        for (kind, menu, has) in [
            ("out_invoice", INVOICES, true),
            ("in_invoice", BILLS, false),
        ] {
            let mut tx = client.transaction().unwrap();
            let posted = "SELECT id FROM account_move WHERE company_id = 1 AND state = 'posted'
                             AND move_type = $1 ORDER BY id LIMIT 1";
            let id: i32 = tx.query_one(posted, &[&kind]).unwrap().get(0);
            assert_eq!(electronic(&mut tx, menu, id), has, "{kind} without files");
            let file = "INSERT INTO ir_attachment
                          (name, type, res_model, res_id, res_field, store_fname, mimetype)
                        VALUES ('a.pdf', 'binary', 'account.move', $1, $2, 'aa/none',
                                'application/pdf') RETURNING id";
            let field = has.then_some("invoice_pdf_report_file");
            let file: i32 = tx.query_one(file, &[&id, &field]).unwrap().get(0);
            let main = "UPDATE account_move SET message_main_attachment_id = $1 WHERE id = $2";
            assert_eq!(tx.execute(main, &[&file, &id]).unwrap(), 1);
            assert_eq!(electronic(&mut tx, menu, id), has, "{kind} with a file");
            tx.rollback().unwrap();
        }
    };
    let thread = std::thread::Builder::new().stack_size(od_invoice::warm::STACK);
    thread.spawn(asked).unwrap().join().unwrap();
}

/// The file of an invoice has the name that the printed report gives it, also when
/// that is the journal's and not Odoo's.
#[test]
fn a_file_is_named_by_the_report_of_the_journal() {
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let asked = move || {
        let mut client = postgres::Client::connect(&database, postgres::NoTls).unwrap();
        let mut tx = client.transaction().unwrap();
        let posted = "SELECT m.id, m.name, m.journal_id FROM account_move m
                        JOIN res_partner p ON p.id = m.commercial_partner_id
                       WHERE m.company_id = 1 AND m.state = 'posted' AND m.move_type = 'out_invoice'
                         AND p.invoice_template_pdf_report_id IS NULL ORDER BY m.id LIMIT 1";
        let posted = tx.query_one(posted, &[]).unwrap();
        let (id, number, journal): (i32, String, i32) =
            (posted.get(0), posted.get(1), posted.get(2));
        let name = |tx: &mut postgres::Transaction<'_>| {
            let printed =
                od_invoice::read::printed(tx, reader(), 1, id, od_invoice::read::Kind::Invoice);
            printed
                .unwrap_or_else(|e| panic!("{id}: {e:?}"))
                .unwrap()
                .name
        };
        let number = number.replace('/', "_");
        assert_eq!(name(&mut tx), format!("{number}.pdf"));
        let own =
            "UPDATE ir_act_report_xml SET print_report_name = jsonb_build_object('en_US', $1::text)
                    WHERE report_name = 'account.report_invoice' RETURNING id";
        let says = "'Products Labels - %s' % (object.name)";
        let report: i32 = tx.query_one(own, &[&says]).unwrap().get(0);
        let of_journal =
            "UPDATE account_journal SET invoice_template_pdf_report_id = $1 WHERE id = $2";
        assert_eq!(tx.execute(of_journal, &[&report, &journal]).unwrap(), 1);
        let named = format!("Products Labels - {number}.pdf");
        assert_eq!(name(&mut tx), named);
        tx.rollback().unwrap();
    };
    let thread = std::thread::Builder::new().stack_size(od_invoice::warm::STACK);
    thread.spawn(asked).unwrap().join().unwrap();
}

/// An invoice is sent as far as it goes without somebody who sends mails: the window does
/// not offer one, the files are made and kept, and no mail is written.
#[test]
fn an_invoice_is_made_without_a_mail() {
    use od_invoice::buttons::{press_on, Answer, Asks};
    let Ok(database) = std::env::var("OD_WEB_TEST_DATABASE") else {
        eprintln!("SKIP: OD_WEB_TEST_DATABASE is not set");
        return;
    };
    let asked = move || {
        let mut client = postgres::Client::connect(&database, postgres::NoTls).unwrap();
        let mut tx = client.transaction().unwrap();
        let posted = "SELECT m.id FROM account_move m
                       WHERE m.company_id = 1 AND m.state = 'posted' AND m.move_type = 'out_invoice'
                         AND NOT EXISTS (SELECT FROM ir_attachment a
                                          WHERE a.res_model = 'account.move' AND a.res_id = m.id)
                       ORDER BY m.id LIMIT 1";
        let id: i32 = tx.query_one(posted, &[]).unwrap().get(0);
        let mails = "SELECT (SELECT count(*) FROM mail_mail) + (SELECT count(*) FROM mail_message
                              WHERE message_type = 'comment')";
        let before: i64 = tx.query_one(mails, &[]).unwrap().get(0);
        let mut press = |answer| {
            let done = press_on(
                &mut tx,
                reader(),
                "account.move",
                id,
                "action_invoice_sent",
                answer,
            );
            done.unwrap_or_else(|e| panic!("{id}: {e:?}"))
        };
        let window = press(None).expect("it asks how").asks;
        let Some(Asks::Wizard(window)) = window else {
            panic!("{window:?}");
        };
        let ways = serde_json::json!(["email"]);
        let offers = format!("{:?}", window.entries).contains("sending_method_checkboxes");
        assert!(!offers, "nobody sends anything from here");
        assert!(window.only_makes, "and the page says so");
        let mail = vec![vec![("sending_method_checkboxes".to_owned(), ways)]];
        assert!(window.can("action_send_and_print"));
        press(Some(Answer::Do(Vec::new(), "action_send_and_print".into())));
        let files = "SELECT count(*) FILTER (WHERE res_field = 'invoice_pdf_report_file'
                                               AND db_datas LIKE '\\x255044462d'::bytea || '%')
                       FROM ir_attachment WHERE res_model = 'account.move' AND res_id = $1";
        let files: i64 = tx.query_one(files, &[&id]).unwrap().get(0);
        assert_eq!(files, 1, "{id} has its PDF");
        let after: i64 = tx.query_one(mails, &[]).unwrap().get(0);
        assert_eq!(after, before);
        // Nobody gets one by asking for what was not offered.
        let answer = Answer::Do(mail, "action_send_and_print".into());
        assert!(press_on(
            &mut tx,
            reader(),
            "account.move",
            id,
            "action_invoice_sent",
            Some(answer)
        )
        .is_err());
        tx.rollback().unwrap();
    };
    let thread = std::thread::Builder::new().stack_size(od_invoice::warm::STACK);
    thread.spawn(asked).unwrap().join().unwrap();
}

/// The administrator, who reads.
fn reader() -> od_invoice::Context {
    od_invoice::Context {
        user: 2,
        today: ruff_python_polyfill::Date::parse("2026-12-30").unwrap(),
        python_minor: 12,
        servers: od_invoice::Servers::Unreachable,
        sends: false,
        filestore: None,
        near: None,
        kept: None,
    }
}

/// The page of the open move `id` in this list.
fn opened(tx: &mut postgres::Transaction<'_>, menu: &str, id: i32) -> od_invoice::read::Page {
    use od_invoice::read;
    let names = vec!["name".to_owned(), "state".to_owned()];
    let wanted = read::Wanted {
        company: 1,
        menu: menu.to_owned(),
        filters: None,
        search: String::new(),
        columns: names.clone(),
        range: (0, 1),
        open: Some(id),
        form: names,
        buttons: false,
    };
    let page = read::page(tx, reader(), &wanted).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    let page = page.expect("the user has the list");
    assert!(page.open.is_some(), "{id}");
    page
}

/// Whether the page of the open move `id` has an electronic invoice.
fn electronic(tx: &mut postgres::Transaction<'_>, menu: &str, id: i32) -> bool {
    opened(tx, menu, id).electronic
}
