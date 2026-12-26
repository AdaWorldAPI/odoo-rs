//! `od-server` — HTTP host for the Odoo→OGAR transpiler frontend.
//!
//! Binds `0.0.0.0:$PORT` (the Railway / PaaS contract) and exposes the
//! `od-codegen` capability over HTTP by invoking the proven CLI as a
//! subprocess. The CLI is the contract: this host serves exactly what
//! `od-codegen` emits — classid resolution (`--classids`, default) and the
//! behavioural-arm action rows (`--actions`) — and cannot drift from it.
//! One route, `/compile`, is in-process instead: it calls
//! `od_ontology::compile_source` directly (see below).
//!
//! ## Why a subprocess, not a library link (corpus routes)
//!
//! `od-ontology`'s emit surfaces are in flux (SurrealQL emit was deprecated
//! 2026-07-06; the transpiler's SDK emitters live in OGAR, not odoo-rs). Rather
//! than couple this host to an internal API that is mid-migration, it shells to
//! the shipped `od-codegen` binary — the one interface that is stable and
//! tested. When odoo-rs grows an in-process `emit_*` / hydration API, swap the
//! subprocess for a direct call behind the same routes. `/compile` is the
//! first route that already made that swap: Odoo `.py` source goes through
//! `od_ontology::compile_source` (`ruff_python_spo` parse →
//! `compile_graph_python::<OdooPort>` lift + mint) with no subprocess.
//!
//! ## Routes
//!
//! - `GET  /health`   — 200 `ok`; the Railway healthcheck target. Also reports
//!   the configured storage backend so a probe shows hydration intent.
//! - `GET  /`         — onboarding page: the env-var contract + storage choice.
//! - `POST /classids` — body = SPO-triple ndjson; returns `od-codegen --classids`
//!   output (table → OGAR render classid map).
//! - `POST /actions`  — body = SPO-triple ndjson; returns `od-codegen --actions`
//!   output (the ActionDef lowering rows).
//! - `POST /codegen/:mode` — the same subprocess call for any `od-codegen`
//!   mode, so a new mode needs no new route.
//! - `GET  /kiosk/account.move` — the account.move form rendered for the
//!   kiosk user through OGAR's RBAC authority, at codebook positions (see
//!   `kiosk.rs`).
//! - `POST /compile`  — body = an Odoo model `.py` source; returns JSON with one
//!   entry per compiled class: name, OGAR-V3 classid (`0x…`, canon-high), and
//!   attribute / association / action counts. 422 when nothing compiles
//!   (unparseable source or no model class), 400 when the body is not UTF-8.
//!
//! ## Storage contract (documented, not yet wired)
//!
//! `STORAGE_BACKEND` selects the intended sink for hydrated output —
//! `lance-graph` (native V3, the canonical sink) or `postgres` (the 3×SPOG
//! facet-table ORM shape). This host writes nothing: it surfaces the choice
//! and its readiness so onboarding is honest about what is and isn't live.
//! The row shape for the `lance-graph` sink exists upstream — OGAR
//! `ogar_from_ruff::lance_sink::compiled_classes_to_noderows` keys each
//! `CompiledClass` by its V3 facet and refuses duplicate keys (OGAR #331) —
//! but the writer that persists those rows belongs with odoo-rs's storage
//! arc and is not called from here.

mod kiosk;

use std::process::Stdio;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use axum::Json;
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path},
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use serde::Serialize;
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::sync::Semaphore;

/// Largest request body any route accepts. The committed corpora are under
/// 0.5 MB; this leaves headroom and refuses anything far larger (413).
const MAX_BODY: usize = 4 * 1024 * 1024;

/// How long one transpile job may run before it is stopped (504).
const JOB_TIMEOUT: Duration = Duration::from_secs(30);

/// How many transpile jobs (subprocess or in-process) run at once; further
/// requests wait for a slot.
const MAX_JOBS: usize = 4;

static JOBS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(MAX_JOBS)));

/// The `od-codegen` binary name. In the container it is on `PATH` (copied next
/// to `od-server`); locally, an absolute path can be supplied via `OD_CODEGEN`.
fn codegen_bin() -> String {
    std::env::var("OD_CODEGEN").unwrap_or_else(|_| "od-codegen".to_string())
}

fn storage_backend() -> String {
    std::env::var("STORAGE_BACKEND").unwrap_or_else(|_| "unset".to_string())
}

/// The router — extracted so integration tests can drive it with `oneshot`
/// (no bind, no subprocess for the in-process `/compile` path).
fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/", get(onboarding))
        .route(
            "/classids",
            post(|body: Bytes| run_codegen("--classids", body)),
        )
        .route(
            "/actions",
            post(|body: Bytes| run_codegen("--actions", body)),
        )
        // convenience: /codegen/<mode> for future modes without new routes
        .route("/codegen/:mode", post(codegen_mode))
        // in-process OGAR-V3 landing: Odoo .py source -> CompiledClass JSON
        .route("/compile", post(compile))
        // the account.move form for the kiosk user, through OGAR's RBAC
        .route("/kiosk/account.move", get(|| async { Html(kiosk::page()) }))
        // what the account.move methods do with one form field
        .route("/kiosk/account.move/field/:name", get(kiosk_field))
        .layer(DefaultBodyLimit::max(MAX_BODY))
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    let app = app();

    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("bind {addr}: {e}"));
    eprintln!(
        "od-server listening on {addr} (storage_backend={})",
        storage_backend()
    );
    axum::serve(listener, app).await.expect("server error");
}

/// One form field's behaviour page; 404 for anything that is not a served
/// form field (unknown names and fields the kiosk policy withholds alike).
async fn kiosk_field(Path(name): Path<String>) -> Result<Html<String>, StatusCode> {
    kiosk::field_page(&name)
        .map(Html)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn health() -> impl IntoResponse {
    // 200 keeps the Railway healthcheck green; the body reports hydration intent.
    (
        StatusCode::OK,
        format!("ok\nstorage_backend={}\n", storage_backend()),
    )
}

async fn onboarding() -> Html<String> {
    let backend = storage_backend();
    Html(format!(
        "<!doctype html><meta charset=utf-8><title>od-server — Odoo→OGAR transpiler</title>\
         <h1>od-server</h1>\
         <p>HTTP host for the Odoo→OGAR transpiler frontend (<code>od-codegen</code>).</p>\
         <h2>Storage backend: <code>{backend}</code></h2>\
         <p>Set <code>STORAGE_BACKEND=lance-graph</code> (native V3, canonical sink) \
         or <code>STORAGE_BACKEND=postgres</code> (3×SPOG facet-table ORM shape). \
         Hydration writer is a follow-up; this host currently serves stateless transpile.</p>\
         <h2>Endpoints</h2>\
         <ul>\
         <li><code>GET  /health</code> — liveness (Railway healthcheck)</li>\
         <li><code>POST /classids</code> — SPO ndjson &rarr; table→classid map</li>\
         <li><code>POST /actions</code> — SPO ndjson &rarr; ActionDef rows</li>\
         <li><code>GET  /kiosk/account.move</code> — the account.move form for the kiosk user</li>\
         <li><code>GET  /kiosk/account.move/field/{{name}}</code> — which methods compute, read and write one form field</li>\
         </ul>\
         <p>Example: <code>curl --data-binary @account.spo.ndjson $URL/classids</code></p>"
    ))
}

async fn codegen_mode(Path(mode): Path<String>, body: Bytes) -> impl IntoResponse {
    // Only the two documented, exit-code-contracted modes are exposed.
    let flag = match mode.as_str() {
        "classids" => "--classids",
        "actions" => "--actions",
        _ => {
            return (
                StatusCode::NOT_FOUND,
                format!("unknown mode {mode:?}; use classids|actions"),
            )
                .into_response()
        }
    };
    run_codegen(flag, body).await.into_response()
}

/// Pipe `body` (SPO ndjson) into `od-codegen <flag> -` and return its stdout.
/// Maps `od-codegen`'s exit-code contract (#512) onto HTTP:
/// `0`→200, `2` (degenerate input)→422, anything else→500.
async fn run_codegen(flag: &str, body: Bytes) -> (StatusCode, String) {
    run_codegen_with(&codegen_bin(), flag, body, JOB_TIMEOUT).await
}

/// [`run_codegen`] with an explicit binary: the subprocess gets a cleared
/// environment (only `PATH`, to find the binary), so nothing the server holds
/// in its environment reaches it; it runs under the job slot and timeout and
/// is killed if the request is dropped or times out.
async fn run_codegen_with(
    bin: &str,
    flag: &str,
    body: Bytes,
    timeout: Duration,
) -> (StatusCode, String) {
    let Ok(_slot) = JOBS.acquire().await else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "job pool closed".to_owned(),
        );
    };
    let mut cmd = Command::new(bin);
    cmd.env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        cmd.env("PATH", path);
    }
    let mut child = match cmd
        .kill_on_drop(true)
        .arg(flag)
        .arg("-") // read the corpus from stdin
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("failed to spawn od-codegen: {e}"),
            );
        }
    };

    // The whole interaction is under one timeout: a child that never reads
    // its stdin would otherwise block the write forever.
    let interaction = async move {
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&body)
                .await
                .map_err(|e| format!("failed to write corpus to od-codegen stdin: {e}"))?;
            // drop stdin → EOF so od-codegen finishes reading
        }
        child
            .wait_with_output()
            .await
            .map_err(|e| format!("od-codegen wait failed: {e}"))
    };
    let out = match tokio::time::timeout(timeout, interaction).await {
        Ok(Ok(o)) => o,
        Ok(Err(e)) => return (StatusCode::INTERNAL_SERVER_ERROR, e),
        // the child is dropped with the future, and kill_on_drop stops it
        Err(_) => {
            return (
                StatusCode::GATEWAY_TIMEOUT,
                format!("od-codegen exceeded {}s", timeout.as_secs()),
            )
        }
    };

    match out.status.code() {
        Some(0) => (
            StatusCode::OK,
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ),
        // exit 2 = degenerate input (empty/malformed ndjson, zero triples) per #512
        Some(2) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ),
        _ => (
            StatusCode::INTERNAL_SERVER_ERROR,
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ),
    }
}

/// Runs `job` on the blocking pool under a slot of `jobs`. The slot moves into
/// the task and is released only when the job finishes, so a job that outlives
/// `timeout` (504 to the caller) still counts against the cap until it ends.
async fn run_blocking_job<T: Send + 'static>(
    jobs: &Arc<Semaphore>,
    timeout: Duration,
    job: impl FnOnce() -> T + Send + 'static,
) -> Result<T, StatusCode> {
    let permit = Arc::clone(jobs)
        .acquire_owned()
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        job()
    });
    match tokio::time::timeout(timeout, task).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(_)) => Err(StatusCode::INTERNAL_SERVER_ERROR),
        Err(_) => Err(StatusCode::GATEWAY_TIMEOUT),
    }
}

// ── in-process OGAR-V3 landing ─────────────────────────────────────────────

/// One compiled class as it lands on the OGAR-V3 substrate — the JSON view of a
/// [`od_ontology`]-produced `CompiledClass`. `classid` is the 32-bit render
/// address (`concept‖app`, canon-high); `attributes`/`associations`/`actions`
/// are the THINK-arm structure + DO-arm counts that travel under that one
/// address. No SurrealQL — the AST landed OGAR-V3-shaped.
#[derive(Serialize)]
struct CompiledClassDto {
    name: String,
    classid: String,
    attributes: usize,
    associations: usize,
    actions: usize,
}

#[derive(Serialize)]
struct CompileResponse {
    count: usize,
    storage_backend: String,
    classes: Vec<CompiledClassDto>,
}

/// `POST /compile` — body = Odoo model `.py` source. Runs the in-process
/// `compile_source` (`ruff_python_spo` parse + `compile_graph_python::<OdooPort>`
/// lift+mint) and returns the OGAR-V3 landing as JSON. Source that fails to
/// parse contributes nothing (ruff's silent-skip invariant), so an empty class
/// list means "no Odoo model found", reported as 422 to match the corpus
/// routes' degenerate-input contract.
async fn compile(body: Bytes) -> impl IntoResponse {
    let src = match std::str::from_utf8(&body) {
        Ok(s) => s,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                "request body must be UTF-8 .py source",
            )
                .into_response()
        }
    };

    let owned = src.to_owned();
    let compiled = match run_blocking_job(&JOBS, JOB_TIMEOUT, move || {
        od_ontology::compile_source(&owned)
    })
    .await
    {
        Ok(c) => c,
        Err(status) => {
            return (
                status,
                "compile did not finish within its slot or time limit",
            )
                .into_response()
        }
    };
    let classes: Vec<CompiledClassDto> = compiled
        .into_iter()
        .map(|cc| CompiledClassDto {
            name: cc.class.name,
            classid: format!("0x{:08x}", cc.facet.facet_classid()),
            attributes: cc.class.attributes.len(),
            associations: cc.class.associations.len(),
            actions: cc.actions.len(),
        })
        .collect();

    if classes.is_empty() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            "no Odoo model compiled from source (unparseable or no model class)",
        )
            .into_response();
    }

    Json(CompileResponse {
        count: classes.len(),
        storage_backend: storage_backend(),
        classes,
    })
    .into_response()
}

#[cfg(test)]
mod tests {
    use super::app;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt; // for `oneshot`

    const ACCOUNT_MOVE: &str = "\
from odoo import models, fields
class AccountMove(models.Model):
    _name = 'account.move'
    name = fields.Char()
    partner_id = fields.Many2one('res.partner')
    line_ids = fields.One2many('account.move.line', 'move_id')
    def _compute_amount(self):
        self.amount_total = 0
";

    async fn post(uri: &str, body: &str) -> (StatusCode, String) {
        let resp = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(uri)
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status();
        let bytes = resp.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The in-process OGAR-V3 landing: real Odoo `.py` → `CompiledClass` JSON,
    /// addressed by the canon-high render classid. `account.move` → `0x02020002`.
    #[tokio::test]
    async fn compile_lands_account_move_on_the_v3_classid() {
        let (status, body) = post("/compile", ACCOUNT_MOVE).await;
        assert_eq!(status, StatusCode::OK, "body: {body}");
        // the OGAR-V3 render address for account.move (concept 0x0202 ‖ Odoo app 0x0002)
        assert!(body.contains("\"0x02020002\""), "classid missing: {body}");
        assert!(
            body.contains("\"name\":\"account_move\""),
            "name missing: {body}"
        );
        // 2 associations (partner_id, line_ids) + 1 action (_compute_amount)
        assert!(body.contains("\"associations\":2"), "assoc count: {body}");
        assert!(body.contains("\"actions\":1"), "action count: {body}");
    }

    /// Non-model source compiles nothing → 422, matching the corpus routes'
    /// degenerate-input contract.
    #[tokio::test]
    async fn compile_rejects_non_model_source() {
        let (status, _) = post("/compile", "print('not a model')").await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    /// The kiosk screen renders the granted fields and names every gap.
    #[tokio::test]
    async fn kiosk_screen_renders_granted_fields_and_names_the_gaps() {
        let resp = app()
            .oneshot(
                Request::builder()
                    .uri("/kiosk/account.move")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        let s = crate::kiosk::account_move_form();
        // Two graphs: the policy hides the amounts and shows the rest of each.
        let sizes: Vec<(u16, usize, usize)> = s
            .graphs
            .iter()
            .map(|g| (g.concept, g.shown.len(), g.hidden.len()))
            .collect();
        assert_eq!(sizes, GRAPH_SIZES);
        assert_eq!((s.unbound.len(), s.unharvested.len()), (0, 0));
        for g in &s.graphs {
            assert!(g.hidden.iter().all(|f| f.contains("amount")));
            assert!(g.shown.iter().all(|(_, f)| !f.contains("amount")));
            // Every shown field is in its own graph's markup at its own
            // codebook position, and no hidden field is served.
            let section = format!("data-class-id=\"0x{:04X}\"", g.concept);
            assert_eq!(g.html.matches(&section).count(), 1, "{section}");
            assert!(body.contains(&g.html));
            for (pos, name) in &g.shown {
                let at = format!(
                    "data-field-pos=\"{pos}\">\n      <dt class=\"fieldview-label\">{name}</dt>"
                );
                assert!(g.html.contains(&at), "{name} not served at {pos}");
            }
            for name in &g.hidden {
                assert!(!body.contains(&format!(">{name}</dt>")), "{name} served");
            }
        }
        assert!(body.contains("No graph binds (0)"));
        assert!(body.contains("Unharvested (0,"));
        assert!(body.contains(GRAPH_LEDGER));
    }

    /// Per graph: `(classid left half, shown, hidden)`. Pinned on the
    /// committed form view, codebook and policy.
    const GRAPH_SIZES: &[(u16, usize, usize)] = &[(0x0202, 43, 1), (0x020E, 41, 1)];
    const GRAPH_LEDGER: &str = "Ledger: 86 form fields = 84 visible + 2 denied + 0 unbound + 0 not admitted + 0 unpositioned.";

    async fn get_page(uri: &str) -> (StatusCode, String) {
        let resp = app()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(body.to_vec()).unwrap())
    }

    /// A field page shows which methods compute, read and write the field,
    /// each with its mapping onto the native contracts.
    #[tokio::test]
    async fn a_field_page_shows_its_methods_and_their_mappings() {
        let (status, body) = get_page("/kiosk/account.move/field/auto_post_until").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Codebook position: account_move.field 40."));
        assert!(body.contains("<h2>Computed by (1)</h2>"));
        assert!(body
            .contains("<li><code>_compute_auto_post_until</code>: missing native contract</li>"));
        // A reader of the field, from the per-method census.
        assert!(body.contains("<code>_get_alerts</code>"));

        // A field of the second graph is served like any other.
        let (status, body) = get_page("/kiosk/account.move/field/partner_id").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("Codebook position: account_move.field#2 "));
        assert!(body.contains("Kiosk ledger: Visible."));
    }

    /// Only served form fields have a page: an unknown name and a field the
    /// policy withholds are both 404, and the form page links neither.
    #[tokio::test]
    async fn a_withheld_or_unknown_field_has_no_page() {
        let s = crate::kiosk::account_move_form();
        let denied = &s.graphs[0].hidden[0];
        for uri in [
            "/kiosk/account.move/field/no_such_field".to_owned(),
            format!("/kiosk/account.move/field/{denied}"),
        ] {
            let (status, _) = get_page(&uri).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        }
        let (_, body) = get_page("/kiosk/account.move").await;
        assert_eq!(
            body.matches("<a href=\"/kiosk/account.move/field/").count(),
            84
        );
        assert!(!body.contains(&format!("/field/{denied}\"")));
    }

    /// A script standing in for od-codegen, written to a fresh temp dir.
    #[cfg(unix)]
    fn script(name: &str, body: &str) -> String {
        use std::os::unix::fs::PermissionsExt;
        let dir =
            std::env::temp_dir().join(format!("od-server-test-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.to_string_lossy().into_owned()
    }

    /// The subprocess sees no server environment beyond PATH. The test process
    /// always holds more (cargo sets `CARGO_PKG_*` for every test run), which
    /// the precondition checks by reading only: the environment is never
    /// written, so this is safe alongside parallel tests.
    #[cfg(unix)]
    #[tokio::test]
    async fn codegen_subprocess_gets_a_cleared_environment() {
        assert!(
            std::env::vars_os().any(|(k, _)| k == "CARGO_PKG_NAME"),
            "precondition: the test process has variables beyond PATH"
        );
        // The child prints variable NAMES only: a failure must never print a
        // value, because the host's environment may hold credentials.
        let bin = script("printenv", "cat >/dev/null; env | cut -d= -f1");
        let (status, out) = super::run_codegen_with(
            &bin,
            "--classids",
            axum::body::Bytes::new(),
            std::time::Duration::from_secs(10),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let names: Vec<&str> = out.lines().collect();
        assert!(names.contains(&"PATH"), "PATH is passed: {names:?}");
        let leaked: Vec<&&str> = names
            .iter()
            .filter(|k| !["PATH", "PWD", "SHLVL", "_"].contains(k))
            .collect();
        assert!(
            leaked.is_empty(),
            "server environment reached the child: {leaked:?}"
        );
    }

    /// Whether `pid` still names a live process (Linux `/proc`; a zombie whose
    /// parent has not reaped it counts as stopped).
    #[cfg(target_os = "linux")]
    fn alive(pid: &str) -> bool {
        match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => stat
                .rsplit_once(") ")
                .is_some_and(|(_, rest)| !rest.starts_with('Z')),
            Err(_) => false,
        }
    }

    /// The child a sleeper script started, read from its pid file, and a check
    /// that it is stopped within two seconds of the timeout.
    #[cfg(target_os = "linux")]
    async fn assert_stopped(pidfile: &std::path::Path) {
        let pid = std::fs::read_to_string(pidfile).expect("the script wrote its pid");
        let pid = pid.trim().to_owned();
        for _ in 0..40 {
            if !alive(&pid) {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        // Clean up before failing, so a failed run leaves nothing behind.
        let _ = std::process::Command::new("kill")
            .arg("-9")
            .arg(&pid)
            .status();
        panic!("the timed-out child {pid} was still running");
    }

    /// A sleeper that records its pid and then becomes the sleep itself
    /// (`exec`), so the recorded pid is the workload.
    #[cfg(unix)]
    fn sleeper(name: &str) -> (String, std::path::PathBuf) {
        let pidfile =
            std::env::temp_dir().join(format!("od-server-test-{}-{name}.pid", std::process::id()));
        let _ = std::fs::remove_file(&pidfile);
        let bin = script(
            name,
            &format!("echo $$ > '{}'\nexec sleep 30", pidfile.display()),
        );
        (bin, pidfile)
    }

    /// A job that runs past the limit is stopped and reported as 504.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_codegen_job_past_the_time_limit_is_stopped() {
        let (bin, pidfile) = sleeper("sleeper");
        let started = std::time::Instant::now();
        let (status, _) = super::run_codegen_with(
            &bin,
            "--classids",
            axum::body::Bytes::new(),
            std::time::Duration::from_millis(300),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        #[cfg(target_os = "linux")]
        assert_stopped(&pidfile).await;
        let _ = pidfile;
    }

    /// A child that never reads stdin cannot block past the limit, even when the
    /// body is larger than the pipe buffer.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_child_that_never_reads_stdin_is_stopped_at_the_limit() {
        let (bin, pidfile) = sleeper("deaf");
        let started = std::time::Instant::now();
        let (status, _) = super::run_codegen_with(
            &bin,
            "--classids",
            axum::body::Bytes::from(vec![b'x'; 1024 * 1024]),
            std::time::Duration::from_millis(300),
        )
        .await;
        assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        #[cfg(target_os = "linux")]
        assert_stopped(&pidfile).await;
        let _ = pidfile;
    }

    /// A blocking job that outlives its timeout keeps its slot until it ends.
    #[tokio::test]
    async fn a_timed_out_blocking_job_keeps_its_slot_until_it_finishes() {
        use std::sync::Arc;
        use std::time::Duration;
        let jobs = Arc::new(tokio::sync::Semaphore::new(1));
        let r = super::run_blocking_job(&jobs, Duration::from_millis(50), || {
            std::thread::sleep(Duration::from_millis(600));
        })
        .await;
        assert_eq!(r, Err(StatusCode::GATEWAY_TIMEOUT));
        assert_eq!(
            jobs.available_permits(),
            0,
            "slot released while the job still runs"
        );
        tokio::time::sleep(Duration::from_millis(900)).await;
        assert_eq!(
            jobs.available_permits(),
            1,
            "slot not returned after the job ended"
        );
    }

    /// A body over the limit is refused before any job runs.
    #[tokio::test]
    async fn an_oversized_body_is_refused() {
        let big = "x".repeat(super::MAX_BODY + 1);
        let (status, _) = post("/compile", &big).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        let (status, _) = post("/classids", &big).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        // Under the limit but over axum's 2 MB default: accepted, so the limit
        // in force is this server's, not the framework default.
        let mid = "x".repeat(3 * 1024 * 1024);
        let (status, _) = post("/compile", &mid).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    /// Non-UTF-8 body → 400.
    #[tokio::test]
    async fn compile_rejects_non_utf8() {
        let resp = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/compile")
                    .body(Body::from(vec![0xff, 0xfe, 0x00]))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }
}
