//! An identity provider that answers from memory. Its tokens have a real signature,
//! and the real verifier checks them.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use http_body_util::BodyExt;
use od_web::{app, Settings};
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey};
use serde_json::json;
use tower::ServiceExt;
use web_login::{HttpFuture, OidcHttp};

const ISSUER: &str = "https://idp.example.test";
const CLIENT: &str = "odoo-web-test";

pub struct Provider {
    key: SigningKey,
    /// The roles of whoever signs in, and the nonce of the sign-in.
    next: Mutex<(Vec<String>, String)>,
}

fn b64(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

impl Provider {
    fn token(&self) -> String {
        let (roles, nonce) = &*self.next.lock().unwrap();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let roles: serde_json::Map<_, _> = roles
            .iter()
            .map(|role| (role.clone(), json!({ "77": "example.test" })))
            .collect();
        let claims = json!({
            "iss": ISSUER, "sub": "4711", "aud": CLIENT, "nonce": nonce,
            "iat": now.as_secs(), "exp": now.as_secs() + 3600,
            "urn:zitadel:iam:org:project:roles": roles,
        });
        let head = json!({ "alg": "ES256", "kid": "k", "typ": "JWT" });
        let signed = format!("{}.{}", b64(head.to_string()), b64(claims.to_string()));
        let signature: Signature = self.key.sign(signed.as_bytes());
        format!("{signed}.{}", b64(signature.to_bytes()))
    }
}

struct Handle(Arc<Provider>);

impl OidcHttp for Handle {
    fn get<'a>(&'a self, url: &'a str) -> HttpFuture<'a> {
        let said = match url.strip_prefix(ISSUER) {
            Some("/.well-known/openid-configuration") => Ok(json!({
                "issuer": ISSUER,
                "authorization_endpoint": format!("{ISSUER}/authorize"),
                "token_endpoint": format!("{ISSUER}/token"),
                "jwks_uri": format!("{ISSUER}/keys"),
            })),
            Some("/keys") => {
                let point = self.0.key.verifying_key().to_sec1_bytes();
                let (x, y) = (b64(&point[1..33]), b64(&point[33..]));
                Ok(json!({ "keys": [
                    { "kty": "EC", "crv": "P-256", "kid": "k", "use": "sig", "x": x, "y": y },
                ] }))
            }
            _ => Err(format!("nothing at {url}")),
        };
        Box::pin(async move { said.map(|json| json.to_string().into_bytes()) })
    }

    fn post_form<'a>(&'a self, _: &'a str, _: &'a [(&'a str, &'a str)]) -> HttpFuture<'a> {
        let token = json!({ "id_token": self.0.token() });
        Box::pin(async move { Ok(token.to_string().into_bytes()) })
    }
}

pub struct Site {
    pub app: Router,
    provider: Arc<Provider>,
}

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Answer {
    pub fn header(&self, name: header::HeaderName) -> &str {
        self.headers.get(name).map_or("", |v| v.to_str().unwrap())
    }
}

impl Site {
    /// The pages on a database, with `roles` as `ODOO_WEB_ROLES` has them.
    pub fn new(database: &str, roles: &str) -> Self {
        Self::with_files(database, roles, "")
    }

    /// The same with Odoo's filestore of the database.
    pub fn with_files(database: &str, roles: &str, filestore: &str) -> Self {
        let get = |name: &str| {
            let value = match name {
                "ODOO_WEB_OIDC_ISSUER" => ISSUER,
                "ODOO_WEB_OIDC_CLIENT_ID" => CLIENT,
                "ODOO_WEB_OIDC_REDIRECT_URL" => "https://odoo.example.test/auth/callback",
                "ODOO_WEB_DATABASE" => database,
                "ODOO_WEB_ROLES" => roles,
                "ODOO_WEB_FILESTORE" => filestore,
                // For trying the lanes by hand.
                "ODOO_WEB_STORAGE" => return std::env::var(name).ok(),
                _ => return None,
            };
            Some(value.to_owned())
        };
        let settings = Settings::from_vars(get).expect("they are complete");
        let provider = Arc::new(Provider {
            key: SigningKey::from_slice(&[7; 32]).unwrap(),
            next: Mutex::default(),
        });
        let app = app(settings, Box::new(Handle(Arc::clone(&provider)))).expect("it starts");
        Self { app, provider }
    }

    pub async fn get(&self, uri: &str, cookie: &str) -> Answer {
        self.get_for(uri, cookie, "document").await
    }

    /// Ask as a browser does for a page of its own, or for one in a frame.
    pub async fn get_for(&self, uri: &str, cookie: &str, to: &str) -> Answer {
        let asked = Request::builder().uri(uri).header(header::COOKIE, cookie);
        let asked = asked.header("sec-fetch-dest", to);
        self.ask(asked.body(Body::empty()).unwrap()).await
    }

    /// Send a form without fields, as a browser does from a page of this `site`.
    pub async fn post(&self, uri: &str, cookie: &str, site: &str) -> Answer {
        self.send(uri, cookie, site, String::new()).await
    }

    /// Send a form. Without a `site` the browser does not say where it is from.
    pub async fn send(&self, uri: &str, cookie: &str, site: &str, form: String) -> Answer {
        let mut asked = Request::post(uri).header(header::COOKIE, cookie);
        if !site.is_empty() {
            asked = asked.header("sec-fetch-site", site);
        }
        self.ask(asked.body(Body::from(form)).unwrap()).await
    }

    async fn ask(&self, asked: Request<Body>) -> Answer {
        let answer = self.app.clone().oneshot(asked).await.unwrap();
        let (parts, body) = answer.into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8_lossy(&body).into_owned(),
        }
    }

    /// Sign in with these roles at the provider: what the callback answers.
    pub async fn sign_in(&self, roles: &[&str], to: &str) -> Answer {
        let start = format!("/auth/login?return_to={}", web_login::urlencode(to));
        let start = self.get(&start, "").await;
        let sent = start.header(header::LOCATION).to_owned();
        let part = |name: &str| {
            let (_, query) = sent.split_once('?').expect("there is a query");
            let mut all = query.split('&').filter_map(|p| p.split_once('='));
            all.find(|(n, _)| *n == name).expect(name).1.to_owned()
        };
        let roles = roles.iter().map(|r| (*r).to_owned()).collect();
        *self.provider.next.lock().unwrap() = (roles, part("nonce"));
        let cookie = start.header(header::SET_COOKIE);
        let cookie = cookie.split(';').next().unwrap();
        let back = format!("/auth/callback?code=c&state={}", part("state"));
        self.get(&back, cookie).await
    }

    /// The session of somebody with these roles.
    pub async fn session(&self, roles: &[&str]) -> String {
        let done = self.sign_in(roles, "/").await;
        assert_eq!(done.status, StatusCode::SEE_OTHER, "{}", done.body);
        let set = done.headers.get_all(header::SET_COOKIE).iter();
        let mut set = set.map(|v| v.to_str().unwrap().split(';').next().unwrap());
        let session = set.find(|c| c.contains("_sid=")).expect("a session");
        session.to_owned()
    }
}
