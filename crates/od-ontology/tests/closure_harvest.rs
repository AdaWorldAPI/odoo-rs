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
    assert_eq!(
        serde_json::to_string_pretty(&fresh).unwrap() + "\n",
        CLOSURE_JSON
    );
}

/// A base reached through `_inherits` lends its fields and those of its own
/// ancestors, and no methods. FAILS IF the delegated base's ancestry is not
/// followed (its parent's field goes missing) or a delegated method leaks.
#[test]
fn a_delegated_base_lends_its_ancestors_fields() {
    let root = std::env::temp_dir().join(format!("od-closure-{}", std::process::id()));
    let write = |rel: &str, text: &str| {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "odoo/addons/base/__manifest__.py",
        "{'name': 'base', 'depends': []}\n",
    );
    write(
        "odoo/orm/models.py",
        "class BaseModel:\n    def mapped(self):\n        pass\n",
    );
    write(
        "addons/x/__manifest__.py",
        "{'name': 'x', 'depends': ['base']}\n",
    );
    write(
        "addons/x/models/move.py",
        "from odoo import fields, models\n\n\
         class Move(models.Model):\n    _name = 'x.move'\n    _inherits = {'x.doc': 'doc_id'}\n\
         \n    doc_id = fields.Many2one('x.doc')\n",
    );
    write(
        "addons/x/models/doc.py",
        "from odoo import fields, models\n\n\
         class Doc(models.Model):\n    _name = 'x.doc'\n    _inherit = ['x.parent']\n\
         \n    title = fields.Char()\n\n    def doc_method(self):\n        pass\n\n\
         class Parent(models.AbstractModel):\n    _name = 'x.parent'\n\
         \n    parent_field = fields.Char()\n\n    def parent_method(self):\n        pass\n",
    );
    let c = closure::harvest(
        &root,
        "x",
        "addons/x/models/move.py",
        "x_move",
        "rev",
        "ruff",
    )
    .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    let roles: Vec<(&str, closure::Role, u32)> = c
        .files
        .iter()
        .flat_map(|f| f.models.iter().map(|m| (m.model.as_str(), m.role, m.hops)))
        .collect();
    assert!(
        roles.contains(&("x_doc", closure::Role::DelegatedBase, 1)),
        "{roles:?}"
    );
    assert!(
        roles.contains(&("x_parent", closure::Role::DelegatedBase, 2)),
        "{roles:?}"
    );
    assert_eq!(c.declarations("parent_field").len(), 1);
    assert_eq!(c.declarations("parent_method"), Vec::new());
    assert_eq!(c.declarations("doc_method"), Vec::new());
    assert!(c.fields().contains("title"));
}
