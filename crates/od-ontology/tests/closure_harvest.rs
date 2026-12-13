//! The committed closure regenerates from the pinned Odoo checkout. Needs
//! `--features cli` and `ODOO_SRC` at `pinned_ore::ODOO_REV` (with the
//! dependency closure's addons and `odoo/orm/models.py` checked out);
//! `REQUIRE_SOURCES=1` turns a missing `ODOO_SRC` into a failure.

use std::path::Path;

use od_ontology::closure::{self, CLOSURE_JSON};
use od_ontology::pinned_ore::{self, ODOO_REV, SOURCE_FILE};
use sha2::{Digest, Sha256};

#[test]
fn the_committed_closure_regenerates_from_source() {
    let Ok(src) = std::env::var("ODOO_SRC") else {
        assert!(
            std::env::var("REQUIRE_SOURCES").as_deref() != Ok("1"),
            "REQUIRE_SOURCES=1 but ODOO_SRC is not set"
        );
        eprintln!("SKIP: ODOO_SRC not set; the closure was not regenerated");
        return;
    };
    let src = Path::new(&src);
    let committed = closure::committed().unwrap();
    for f in committed
        .files
        .iter()
        .map(|f| (&f.path, &f.sha256))
        .chain([(&committed.framework.path, &committed.framework.sha256)])
    {
        let bytes = std::fs::read(src.join(f.0)).unwrap();
        assert_eq!(&format!("{:x}", Sha256::digest(&bytes)), f.1, "{}", f.0);
    }
    let provenance: serde_json::Value = serde_json::from_str(pinned_ore::ORE_PROVENANCE).unwrap();
    let fresh = closure::harvest(
        src,
        "account",
        SOURCE_FILE,
        "account_move",
        ODOO_REV,
        provenance["ruff_rev"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(serde_json::to_string_pretty(&fresh).unwrap() + "\n", CLOSURE_JSON);
}
