//! Posts `account.move` drafts in an Odoo database.
//!
//! ```text
//! od-post "<connection string>" <user id> <move id>[,<move id>...]...
//! ```
//!
//! Each argument is posted in one transaction of its own, a comma-separated
//! list as a batch, and a blank line follows each. The exit status is 1 when any was not posted.

use od_posting::{post, Context, PostError};
use postgres::{Client, NoTls};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [url, uid, ids @ ..] = args.as_slice() else {
        eprintln!("usage: od-post <connection string> <user id> <move id>[,<move id>...]...");
        return ExitCode::from(2);
    };
    let (Ok(uid), Ok(ids)) = (
        uid.parse::<i32>(),
        ids.iter()
            .map(|batch| {
                batch
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<Vec<i32>, _>>()
            })
            .collect::<Result<Vec<_>, _>>(),
    ) else {
        eprintln!("ids are numbers");
        return ExitCode::from(2);
    };
    let mut client = match Client::connect(url, NoTls) {
        Ok(client) => client,
        Err(e) => {
            eprintln!("cannot connect: {e}");
            return ExitCode::FAILURE;
        }
    };
    let ctx = Context {
        today: chrono::Local::now().date_naive(),
        uid,
        can_review: true,
    };
    let mut status = ExitCode::SUCCESS;
    for batch in ids {
        match post(&mut client, &ctx, &batch) {
            Ok(posted) => {
                for p in posted {
                    println!("{}\tposted\t{}", p.id, p.name);
                }
            }
            Err(e) => {
                let kind = match &e {
                    PostError::Refused(_) => "refused",
                    PostError::Unsupported(_) => "unsupported",
                    _ => "failed",
                };
                println!("{}\t{kind}\t{e}", batch[0]);
                status = ExitCode::FAILURE;
            }
        }
        println!();
    }
    status
}
