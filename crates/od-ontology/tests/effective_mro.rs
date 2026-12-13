//! The effective method resolution order, recovered from source, on small
//! synthetic Odoo trees. Each case states the order Odoo would build and, when
//! `python3` is available, checks it against an independent reference
//! (`tools/odoo_mro_reference.py`) that composes real Python classes and lets
//! Python compute C3 itself.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use od_ontology::closure::{self, Closure, DeclKind};

/// A synthetic Odoo checkout in a fresh temporary directory.
struct Tree(PathBuf);

impl Tree {
    fn new(tag: &str) -> Tree {
        // Tests run in parallel and two may share a tag: each fixture gets
        // its own directory.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "od-mro-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        let t = Tree(root);
        t.write(
            "odoo/addons/base/__manifest__.py",
            "{'name': 'base', 'depends': []}\n",
        );
        t.write("odoo/addons/base/__init__.py", "from . import models\n");
        t.write(
            "odoo/addons/base/models/__init__.py",
            "from . import base\n",
        );
        t.write(
            "odoo/addons/base/models/base.py",
            "from odoo import models\n\nclass Base(models.AbstractModel):\n    _name = 'base'\n",
        );
        t.write(
            "odoo/orm/models.py",
            "class BaseModel:\n    def write(self):\n        pass\n",
        );
        t
    }

    fn write(&self, rel: &str, text: &str) {
        let path = self.0.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// An addon whose `__init__.py` imports `models`, which imports `files`
    /// in the given order.
    fn addon(&self, name: &str, depends: &[&str], files: &[(&str, &str)]) {
        let deps: Vec<String> = depends.iter().map(|d| format!("'{d}'")).collect();
        self.write(
            &format!("addons/{name}/__manifest__.py"),
            &format!("{{'name': '{name}', 'depends': [{}]}}\n", deps.join(", ")),
        );
        self.write(
            &format!("addons/{name}/__init__.py"),
            "from . import models\n",
        );
        let imports: String = files
            .iter()
            .flat_map(|(f, _)| ["from . import ", f, "\n"])
            .collect();
        self.write(&format!("addons/{name}/models/__init__.py"), &imports);
        for (f, text) in files {
            self.write(
                &format!("addons/{name}/models/{f}.py"),
                &format!("from odoo import fields, models\n\n{text}"),
            );
        }
    }

    fn closure(&self, addon: &str, file: &str, model: &str) -> Closure {
        closure::harvest(&self.0, addon, file, model, "rev", "ruff").unwrap()
    }

    /// The independent reference's raw report, or `None` when `python3` is
    /// not installed.
    fn reference_report(&self, model: &str, addons: &[&str]) -> Option<serde_json::Value> {
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/odoo_mro_reference.py");
        let out = Command::new("python3")
            .arg("-I")
            .arg(script)
            .arg(&self.0)
            .arg(model)
            .args(addons)
            .output()
            .ok()?;
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        Some(serde_json::from_slice(&out.stdout).unwrap())
    }

    /// The independent reference's order, as `path:model` strings, or `None`
    /// when `python3` is not installed. Panics on a reference refusal.
    fn reference(&self, model: &str, addons: &[&str]) -> Option<Vec<String>> {
        let v = self.reference_report(model, addons)?;
        assert_eq!(
            v["refusals"],
            serde_json::json!([]),
            "reference refused: {v}"
        );
        assert_eq!(
            v["registry_bases_unassigned"],
            serde_json::json!([]),
            "reference could not assign bases: {v}"
        );
        Some(
            v["mro"]
                .as_array()
                .unwrap_or_else(|| panic!("reference refused: {v}"))
                .iter()
                .map(|e| format!("{}:{}", e[0].as_str().unwrap(), e[1].as_str().unwrap()))
                .collect(),
        )
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn order(c: &Closure) -> Vec<String> {
    c.mro
        .iter()
        .map(|e| format!("{}:{}", e.path, e.model))
        .collect()
}

/// The paths declaring `name`, most specific first.
fn declaring(c: &Closure, name: &str) -> Vec<String> {
    c.declarations(name).into_iter().map(|d| d.path).collect()
}

/// Asserts the harvested order equals `expected` and, where Python runs, the
/// reference's order.
fn assert_order(t: &Tree, c: &Closure, model: &str, addons: &[&str], expected: &[&str]) {
    assert!(c.mro_refusals.is_empty(), "{:?}", c.mro_refusals);
    assert_eq!(order(c), expected);
    if let Some(reference) = t.reference(model, addons) {
        assert_eq!(order(c), reference, "the Python reference disagrees");
    }
}

const MOVE: &str = "addons/x/models/move.py";

fn two_mixins(inherit: &str) -> Tree {
    let t = Tree::new(&format!("mixins-{}", inherit.len()));
    t.addon(
        "x",
        &["base"],
        &[
            (
                "mixins",
                "class A(models.AbstractModel):\n    _name = 'x.a'\n\n    def m(self):\n        pass\n\n\
                 class B(models.AbstractModel):\n    _name = 'x.b'\n\n    def m(self):\n        pass\n",
            ),
            (
                "move",
                &format!("class Move(models.Model):\n    _name = 'x.move'\n    _inherit = {inherit}\n"),
            ),
        ],
    );
    t
}

/// Two mixins declare `m`; `_inherit`'s source order decides, and reversing
/// it reverses the first declaration. FAILS IF `_inherit` is read sorted.
#[test]
fn two_mixins_resolve_in_inherit_source_order() {
    let t = two_mixins("['x.b', 'x.a']");
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "addons/x/models/mixins.py:x_b",
            "addons/x/models/mixins.py:x_a",
            "odoo/addons/base/models/base.py:base",
        ],
    );
    assert_eq!(c.declarations("m")[0].model, "x_b");
    // The closure records `_inherit` in source order too.
    let inherit = &c
        .files
        .iter()
        .find(|f| f.path == MOVE)
        .map_or(&c.primary, |f| &f.models[0])
        .inherit;
    assert_eq!(inherit, &["x_b", "x_a"]);
    let t = two_mixins("['x.a', 'x.b']");
    let c = t.closure("x", MOVE, "x_move");
    assert_eq!(c.declarations("m")[0].model, "x_a");
    assert_eq!(c.declarations("m")[1].model, "x_b");
}

/// D(A, B) with A(C) and B(C), `m` on C and B: C3 gives D, A, B, C, so B
/// wins; a parent-first depth-first walk would reach C first.
#[test]
fn a_diamond_follows_c3_not_depth_first() {
    let t = Tree::new("diamond");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "mixins",
                "class C(models.AbstractModel):\n    _name = 'x.c'\n\n    def m(self):\n        pass\n\n\
                 class A(models.AbstractModel):\n    _name = 'x.a'\n    _inherit = ['x.c']\n\n\
                 class B(models.AbstractModel):\n    _name = 'x.b'\n    _inherit = ['x.c']\n\n    def m(self):\n        pass\n",
            ),
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n    _inherit = ['x.a', 'x.b']\n",
            ),
        ],
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "addons/x/models/mixins.py:x_a",
            "addons/x/models/mixins.py:x_b",
            "addons/x/models/mixins.py:x_c",
            "odoo/addons/base/models/base.py:base",
        ],
    );
    assert_eq!(declaring(&c, "m")[0], "addons/x/models/mixins.py");
    assert_eq!(c.declarations("m")[0].model, "x_b");
}

/// An extension in a later-loaded addon comes before the definition, and
/// between two addons of one depth the later name loads last and wins.
/// FAILS IF the model's own file is assumed first, or the name tie is lost.
#[test]
fn a_later_extension_overrides_and_addon_ties_break_by_name() {
    let t = Tree::new("extension");
    t.addon(
        "x",
        &["base"],
        &[(
            "move",
            "class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
        )],
    );
    for addon in ["y_a", "y_b"] {
        t.addon(
            addon,
            &["x"],
            &[(
                "move",
                "class Move(models.Model):\n    _inherit = 'x.move'\n\n    def m(self):\n        pass\n",
            )],
        );
    }
    t.addon("z", &["y_a", "y_b"], &[]);
    let c = t.closure("z", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x", "y_a", "y_b", "z"],
        &[
            "addons/y_b/models/move.py:x_move",
            "addons/y_a/models/move.py:x_move",
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
    // The model's own file holds no member here (its methods are the ore),
    // so the first declaration is the latest extension's.
    assert_eq!(declaring(&c, "m")[0], "addons/y_b/models/move.py");
    assert_eq!(declaring(&c, "m")[1], "addons/y_a/models/move.py");
}

/// An extension that adds a mixin to an existing model: `LastOrderedSet`
/// moves `base` behind the new mixin, so the order stays consistent and the
/// mixin precedes `base`. FAILS IF a repeated base keeps its first position.
#[test]
fn an_extension_adding_a_mixin_moves_base_last() {
    let t = Tree::new("addmixin");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n",
            ),
            (
                "mixin",
                "class C(models.AbstractModel):\n    _name = 'x.c'\n\n    def m(self):\n        pass\n",
            ),
            (
                "ext",
                "class Ext(models.Model):\n    _name = 'x.move'\n    _inherit = ['x.move', 'x.c']\n",
            ),
        ],
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/ext.py:x_move",
            "addons/x/models/move.py:x_move",
            "addons/x/models/mixin.py:x_c",
            "odoo/addons/base/models/base.py:base",
        ],
    );
    assert_eq!(c.declarations("m")[0].model, "x_c");
}

/// A cooperative continuation from a declaration is the next declaration of
/// the member at a higher order position.
#[test]
fn a_continuation_is_the_next_declaration_in_order() {
    let t = two_mixins("['x.b', 'x.a']");
    let c = t.closure("x", MOVE, "x_move");
    let d = c.declarations("m");
    let from_b = d.iter().position(|d| d.model == "x_b").unwrap();
    let next = &d[from_b + 1];
    assert_eq!(next.model, "x_a");
    assert!(next.mro_index > d[from_b].mro_index);
}

/// `_inherits` delegates fields and no methods, and delegation is not class
/// inheritance: the delegated model is not in the order.
#[test]
fn delegation_lends_fields_outside_the_order() {
    let t = Tree::new("delegation");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "doc",
                "class Doc(models.Model):\n    _name = 'x.doc'\n\n    title = fields.Char()\n\n    def m(self):\n        pass\n",
            ),
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n    _inherits = {'x.doc': 'doc_id'}\n\n    doc_id = fields.Many2one('x.doc')\n",
            ),
        ],
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
    assert_eq!(c.declarations("m"), Vec::new());
    let title = c.declarations("title");
    assert_eq!(title.len(), 1);
    assert_eq!((title[0].kind, title[0].mro_index), (DeclKind::Field, None));
}

/// A parent that is not installed, a conditional import that could register
/// a model, and an `_inherit` list without `_name` leave the order
/// underived; declarations then come in the fallback order, every one with
/// no order position.
#[test]
fn an_undecidable_order_is_refused_not_guessed() {
    let cases: [(&str, &str); 8] = [
        (
            "missing",
            "class Move(models.Model):\n    _name = 'x.move'\n    _inherit = ['x.absent']\n\n    def m(self):\n        pass\n",
        ),
        (
            "conditional",
            "import os\nif os.environ.get('X'):\n    from . import other\n\n\
             class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
        ),
        (
            "nameless",
            "class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n\n\
             class Mixin(models.AbstractModel):\n    _inherit = ['x.move']\n",
        ),
        (
            "inconsistent",
            "class X(models.AbstractModel):\n    _name = 'x.x'\n\n\
             class Y(models.AbstractModel):\n    _name = 'x.y'\n\n\
             class A(models.AbstractModel):\n    _name = 'x.a'\n    _inherit = ['x.x', 'x.y']\n\n\
             class B(models.AbstractModel):\n    _name = 'x.b'\n    _inherit = ['x.y', 'x.x']\n\n\
             class Move(models.Model):\n    _name = 'x.move'\n    _inherit = ['x.a', 'x.b']\n\n    def m(self):\n        pass\n",
        ),
        (
            "nonliteral",
            "PARENTS = ['base']\n\nclass Move(models.Model):\n    _name = 'x.move'\n    _inherit = PARENTS\n\n    def m(self):\n        pass\n",
        ),
        (
            "partial",
            "PARENT = 'base'\n\nclass Move(models.Model):\n    _name = 'x.move'\n    _inherit = ['base', PARENT]\n\n    def m(self):\n        pass\n",
        ),
        (
            "handler",
            "try:\n    import vobject\nexcept ImportError:\n    from . import other\n\n\
             class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
        ),
        (
            "orelse",
            "try:\n    import vobject\nexcept ImportError:\n    vobject = None\nelse:\n    from . import other\n\n\
             class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
        ),
    ];
    for (tag, text) in cases {
        let t = Tree::new(tag);
        t.addon("x", &["base"], &[("move", text)]);
        // What the undecided blocks import: a module that registers a model.
        t.write(
            "addons/x/models/other.py",
            "from odoo import models\n\nclass Ext(models.Model):\n    _inherit = 'x.move'\n\n    def m(self):\n        pass\n",
        );
        let c = t.closure("x", MOVE, "x_move");
        assert!(c.mro.is_empty(), "{tag}: {:?}", c.mro);
        assert!(!c.mro_refusals.is_empty(), "{tag}");
        assert!(
            c.declarations("m").iter().all(|d| d.mro_index.is_none()),
            "{tag}"
        );
        if let Some(v) = t.reference_report("x.move", &["x"]) {
            assert_ne!(v["refusals"], serde_json::json!([]), "{tag}: reference {v}");
        }
    }
}

/// `from .models.move import Move` runs `models/__init__.py` first, so an
/// extension that package imports after `move` is part of the order.
#[test]
fn a_parent_package_runs_before_the_imported_module() {
    let t = Tree::new("parent");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
            ),
            (
                "ext",
                "class Ext(models.Model):\n    _inherit = 'x.move'\n\n    def m(self):\n        pass\n",
            ),
        ],
    );
    t.write("addons/x/__init__.py", "from .models.move import Move\n");
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/ext.py:x_move",
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}

/// A block that runs only on an exception, and imports a module registering
/// no model, cannot change the order and is not refused.
#[test]
fn an_undecided_import_that_registers_no_model_is_neutral() {
    let t = Tree::new("neutral");
    t.addon(
        "x",
        &["base"],
        &[(
            "move",
            "try:\n    from werkzeug.utils import send_file\nexcept ImportError:\n    from .vendor import send_file\n\n\
             class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
        )],
    );
    t.write("addons/x/models/vendor.py", "def send_file():\n    pass\n");
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}

/// A class with no bases is not a model class: its `_name` registers nothing
/// and cannot displace the real definition.
#[test]
fn a_plain_class_is_not_a_definition() {
    let t = Tree::new("plain");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
            ),
            (
                "helper",
                "class Helper:\n    _name = 'x.move'\n    _inherit = ['x.absent']\n",
            ),
        ],
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}

/// A model whose dotted name has an underscore is found from its
/// underscore-normalised name, by both sides.
#[test]
fn an_underscored_model_name_is_found() {
    let t = Tree::new("underscore");
    t.addon(
        "x",
        &["base"],
        &[(
            "move",
            "class Move(models.Model):\n    _name = 'x.foo_bar'\n\n    def m(self):\n        pass\n",
        )],
    );
    let c = t.closure("x", MOVE, "x_foo_bar");
    assert_order(
        &t,
        &c,
        "x_foo_bar",
        &["x"],
        &[
            "addons/x/models/move.py:x_foo_bar",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}

/// A `finally` block always runs after its `try` body.
#[test]
fn a_finally_import_runs() {
    let t = Tree::new("finally");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n\n    def m(self):\n        pass\n",
            ),
            (
                "ext",
                "class Ext(models.Model):\n    _inherit = 'x.move'\n\n    def m(self):\n        pass\n",
            ),
        ],
    );
    t.write(
        "addons/x/models/__init__.py",
        "try:\n    from . import move\nfinally:\n    from . import ext\n",
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/ext.py:x_move",
            "addons/x/models/move.py:x_move",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}

/// `if TYPE_CHECKING:` never runs, so an import under it does not move a
/// definition earlier.
#[test]
fn a_type_checking_import_is_not_executed() {
    let t = Tree::new("typing");
    t.addon(
        "x",
        &["base"],
        &[
            (
                "first",
                "import typing\nif typing.TYPE_CHECKING:\n    from . import second\n\n\
                 class A(models.AbstractModel):\n    _name = 'x.a'\n\n    def m(self):\n        pass\n",
            ),
            (
                "second",
                "class Ext(models.AbstractModel):\n    _inherit = 'x.a'\n\n    def m(self):\n        pass\n",
            ),
            (
                "move",
                "class Move(models.Model):\n    _name = 'x.move'\n    _inherit = ['x.a']\n",
            ),
        ],
    );
    let c = t.closure("x", MOVE, "x_move");
    assert_order(
        &t,
        &c,
        "x.move",
        &["x"],
        &[
            "addons/x/models/move.py:x_move",
            "addons/x/models/second.py:x_a",
            "addons/x/models/first.py:x_a",
            "odoo/addons/base/models/base.py:base",
        ],
    );
}
