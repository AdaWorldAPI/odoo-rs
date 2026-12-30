//! Tries the pages on a database of this machine, without an identity provider:
//! `local "<connection string>" <user id> [<filestore>]` serves them on 127.0.0.1:8099 and says
//! which cookie a browser has to send. Its buttons do what they say in that database.

#[path = "../tests/support/mod.rs"]
mod support;

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (database, user, files) = match &args[..] {
        [database, user] => (database, user, ""),
        [database, user, files] => (database, user, &**files),
        _ => {
            eprintln!("usage: local <connection string> <user id> [<filestore>]");
            std::process::exit(2);
        }
    };
    let site = support::Site::with_files(database, &format!("local={user}+act"), files);
    println!("{}", site.session(&["local"]).await);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8099").await;
    let listener = listener.expect("the port is free");
    axum::serve(listener, site.app).await.expect("it serves");
}
