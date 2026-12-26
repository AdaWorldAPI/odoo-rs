//! `od-ore-harvest` — regenerate the committed `account.move` ore and the
//! class proposals built from it.
//!
//! ```sh
//! # Ore and proposals (needs an Odoo checkout at pinned_ore::ODOO_REV):
//! ODOO_SRC=/path/to/odoo cargo run -p od-ontology --features cli --bin od-ore-harvest
//! # Proposals only, from the committed ore:
//! cargo run -p od-ontology --features cli --bin od-ore-harvest
//! ```
//!
//! Writes `data/account_move.9cd6f090.ore.ndjson`, its provenance file, the
//! model's closure (`data/account_move.9cd6f090.closure.json`, see
//! [`od_ontology::closure`]), `data/account_move.9cd6f090.proposals.json` and
//! `data/account_move.9cd6f090.value_parity.json` (the PostgreSQL witness against the lift,
//! see [`od_ontology::value_parity`]). Reads Odoo source and runs nothing of Odoo.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use od_ontology::odoo_class_proposals;
use od_ontology::pinned_ore::{self, ODOO_REV, SOURCE_FILE, SOURCE_SHA256};
use od_ontology::value_parity;
use sha2::{Digest, Sha256};

fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// The ruff revision cargo resolved, from the workspace `Cargo.lock`.
fn ruff_rev() -> Result<String, String> {
    let lock =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock"))
            .map_err(|e| format!("Cargo.lock: {e}"))?;
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line == "name = \"ruff_python_spo\"" {
            for l in lines.by_ref().take(3) {
                if let Some(rev) = l
                    .strip_prefix("source = \"git+https://github.com/AdaWorldAPI/ruff?branch=main#")
                    .and_then(|r| r.strip_suffix('"'))
                {
                    return Ok(rev.to_string());
                }
            }
        }
    }
    Err("Cargo.lock has no git source for ruff_python_spo".into())
}

/// Refuses a checkout that is not at the pinned Odoo revision: every file
/// this tool writes records [`ODOO_REV`] as its source.
fn check_revision(src: &Path) -> Result<(), String> {
    let out = Command::new("git")
        .args(["-c", "safe.directory=*", "-C"])
        .arg(src)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| e.to_string())?;
    let head = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if head != ODOO_REV {
        return Err(format!("ODOO_SRC is at {head:?}, expected {ODOO_REV}"));
    }
    Ok(())
}

fn harvest_ore(src: &Path) -> Result<(), String> {
    check_revision(src)?;
    let source = std::fs::read(src.join(SOURCE_FILE)).map_err(|e| format!("{SOURCE_FILE}: {e}"))?;
    let digest = format!("{:x}", Sha256::digest(&source));
    if digest != SOURCE_SHA256 {
        return Err(format!(
            "{SOURCE_FILE} has sha256 {digest}, expected {SOURCE_SHA256}"
        ));
    }
    let source = String::from_utf8(source).map_err(|e| e.to_string())?;
    let triples = pinned_ore::harvest(&source);
    let provenance = serde_json::json!({
        "source": "odoo",
        "source_commit": ODOO_REV,
        "source_license": "LGPL-3.0",
        "file": SOURCE_FILE,
        "file_sha256": SOURCE_SHA256,
        "harvester": "ruff_python_spo::extract_from_source + ruff_spo_triplet::expand",
        "ruff_rev": ruff_rev()?,
        "triples": triples.len(),
    });
    std::fs::write(
        data_dir().join("account_move.9cd6f090.ore.ndjson"),
        pinned_ore::to_ndjson(&triples),
    )
    .map_err(|e| e.to_string())?;
    std::fs::write(
        data_dir().join("account_move.9cd6f090.ore.provenance.json"),
        serde_json::to_string_pretty(&provenance).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "ore: {} triples from {SOURCE_FILE} at {ODOO_REV}",
        triples.len()
    );
    let closure = od_ontology::closure::harvest(
        src,
        "account",
        SOURCE_FILE,
        "account_move",
        ODOO_REV,
        &ruff_rev()?,
    )?;
    std::fs::write(
        data_dir().join("account_move.9cd6f090.closure.json"),
        serde_json::to_string_pretty(&closure).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "closure: {} addons, {} files",
        closure.addons.len(),
        closure.files.len()
    );
    Ok(())
}

/// The output of `git -C src <args>`, or what git said when it failed.
fn git(src: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .args(["-c", "safe.directory=*", "-C"])
        .arg(src)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

/// Every `.py` under `dir` in the pinned commit, sorted. A directory the
/// commit does not have gives none: an addon lives under one of two roots.
fn python_under(src: &Path, dir: &str, out: &mut Vec<String>) -> Result<(), String> {
    let listed = git(
        src,
        &["ls-tree", "-r", "-z", "--name-only", ODOO_REV, "--", dir],
    )?;
    let mut found = Vec::new();
    for path in listed.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let path = String::from_utf8(path.to_vec()).map_err(|e| e.to_string())?;
        if path.ends_with(".py") {
            found.push(path);
        }
    }
    found.sort();
    out.extend(found);
    Ok(())
}

/// The models `account.move`'s relations reach, with what the harvest says of
/// each: its fields, its methods and the comodels of its own relations.
///
/// Reads the `models/` directory of every addon in the committed closure with
/// the same ruff front end as the ore, keeps the `has_field`, `has_function`,
/// `target` and `relation_kind` triples, and writes those of the models within
/// four relation hops of `account.move`. A relation path of a method
/// (`invoice_payment_term_id.early_discount`) is checked against this file.
fn harvest_comodels(src: &Path) -> Result<(), String> {
    check_revision(src)?;
    let closure: od_ontology::closure::Closure = serde_json::from_str(
        &std::fs::read_to_string(data_dir().join("account_move.9cd6f090.closure.json"))
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for addon in &closure.addons {
        for root in ["addons", "odoo/addons"] {
            python_under(src, &format!("{root}/{addon}/models"), &mut files)?;
        }
    }
    let keep = ["has_field", "has_function", "target", "relation_kind"];
    let mut all = Vec::new();
    for rel in &files {
        // The file as the pinned commit has it, whatever the working tree
        // holds: the provenance names the commit.
        let source = git(src, &["show", &format!("{ODOO_REV}:{rel}")])?;
        let source = String::from_utf8(source).map_err(|e| format!("{rel}: {e}"))?;
        all.extend(
            pinned_ore::harvest(&source)
                .into_iter()
                .filter(|t| keep.contains(&t.p.as_str())),
        );
    }
    // Models within four hops of account.move over `target` edges.
    let model_of = |subject: &str| {
        let rest = subject.strip_prefix("odoo:").unwrap_or(subject);
        format!("odoo:{}", rest.split('.').next().unwrap_or(rest))
    };
    // Start from the model and the models it inherits from: a relation the
    // model has from a mixin (`message_main_attachment_id`, from mail.thread)
    // is declared on the mixin.
    let mut reach = std::collections::BTreeSet::from(["odoo:account_move".to_string()]);
    reach.extend(
        closure
            .files
            .iter()
            .flat_map(|f| f.models.iter())
            .map(|d| format!("odoo:{}", d.model)),
    );
    for _ in 0..4 {
        let next: Vec<String> = all
            .iter()
            .filter(|t| t.p == "target" && reach.contains(&model_of(&t.s)))
            .map(|t| format!("odoo:{}", t.o.replace('.', "_")))
            .collect();
        reach.extend(next);
    }
    let mut kept: Vec<_> = all
        .into_iter()
        .filter(|t| reach.contains(&model_of(&t.s)) && model_of(&t.s) != "odoo:account_move")
        .collect();
    kept.sort_by(|a, b| (&a.s, &a.p, &a.o).cmp(&(&b.s, &b.p, &b.o)));
    kept.dedup_by(|a, b| a.s == b.s && a.p == b.p && a.o == b.o);
    std::fs::write(
        data_dir().join("account_move.9cd6f090.comodels.ndjson"),
        pinned_ore::to_ndjson(&kept),
    )
    .map_err(|e| e.to_string())?;
    let provenance = serde_json::json!({
        "source": "odoo",
        "source_commit": ODOO_REV,
        "source_license": "LGPL-3.0",
        "addons": closure.addons,
        "files_read": files.len(),
        "harvester": "ruff_python_spo::extract_from_source + ruff_spo_triplet::expand",
        "ruff_rev": ruff_rev()?,
        "predicates": keep,
        "models": reach.len() - 1,
        "triples": kept.len(),
    });
    std::fs::write(
        data_dir().join("account_move.9cd6f090.comodels.provenance.json"),
        serde_json::to_string_pretty(&provenance).map_err(|e| e.to_string())? + "\n",
    )
    .map_err(|e| e.to_string())?;
    println!(
        "comodels: {} triples of {} models from {} files",
        kept.len(),
        reach.len() - 1,
        files.len()
    );
    Ok(())
}

fn run() -> Result<(), String> {
    if std::env::var_os("OD_COMODELS_ONLY").is_some() {
        let src = std::env::var("ODOO_SRC").map_err(|_| "OD_COMODELS_ONLY needs ODOO_SRC")?;
        return harvest_comodels(Path::new(&src));
    }
    if let Ok(src) = std::env::var("ODOO_SRC") {
        harvest_ore(Path::new(&src))?;
        harvest_comodels(Path::new(&src))?;
    } else {
        println!("ODOO_SRC not set: the committed ore is kept");
    }
    // Re-read the ore from disk so a just-written ore is the one used.
    let ore = std::fs::read_to_string(data_dir().join("account_move.9cd6f090.ore.ndjson"))
        .map_err(|e| e.to_string())?;
    let provenance =
        std::fs::read_to_string(data_dir().join("account_move.9cd6f090.ore.provenance.json"))
            .map_err(|e| e.to_string())?;
    // The closure as written now, not the copy compiled into the binary.
    let closure = std::fs::read_to_string(data_dir().join("account_move.9cd6f090.closure.json"))
        .map_err(|e| e.to_string())?;
    let json = odoo_class_proposals::render_with(&ore, &provenance, &closure)?;
    std::fs::write(
        data_dir().join("account_move.9cd6f090.proposals.json"),
        json,
    )
    .map_err(|e| e.to_string())?;
    println!("proposals: data/account_move.9cd6f090.proposals.json");
    std::fs::write(
        data_dir().join("account_move.9cd6f090.value_parity.json"),
        value_parity::render_with(&closure)?,
    )
    .map_err(|e| e.to_string())?;
    println!("value parity: data/account_move.9cd6f090.value_parity.json");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("od-ore-harvest: {e}");
            ExitCode::FAILURE
        }
    }
}
