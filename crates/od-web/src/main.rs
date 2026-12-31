//! `od-web`: serves the pages on `$PORT`.

use std::process::ExitCode;

use od_web::{app, Settings};

/// The values of Python's kind that a page is made with are many and small.
#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> ExitCode {
    match serve().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("od-web: {why}");
            ExitCode::FAILURE
        }
    }
}

async fn serve() -> Result<(), String> {
    let settings = Settings::from_vars(|name| std::env::var(name).ok());
    let settings = settings.map_err(|e| e.to_string())?;
    let app = app(settings, Box::new(web_login::ReqwestHttp::new()))?;
    let port = match std::env::var("PORT") {
        Ok(port) => port.parse().map_err(|_| "PORT is no port".to_owned())?,
        Err(_) => 8080,
    };
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port))
        .await
        .map_err(|e| format!("port {port}: {e}"))?;
    eprintln!("od-web: listening on {port}");
    axum::serve(listener, app).await.map_err(|e| e.to_string())
}
