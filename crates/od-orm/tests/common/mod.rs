//! What the tests here have in common.

/// Odoo's class for a type of fields, as the registry is exported.
pub fn class_of(kind: &str) -> &'static str {
    match kind {
        "boolean" => "fields_misc.Boolean",
        "json" => "fields_misc.Json",
        "integer" => "fields_numeric.Integer",
        "float" => "fields_numeric.Float",
        "monetary" => "fields_numeric.Monetary",
        "char" => "fields_textual.Char",
        "html" => "fields_textual.Html",
        "date" => "fields_temporal.Date",
        "binary" => "fields_binary.Binary",
        "many2one" => "fields_relational.Many2one",
        "one2many" => "fields_relational.One2many",
        "many2many" => "fields_relational.Many2many",
        kind => panic!("the class of a {kind}"),
    }
}

/// The environment of the superuser, whom nothing is checked for.
#[allow(dead_code)]
pub fn root() -> std::rc::Rc<ruff_python_polyfill::Env> {
    std::rc::Rc::new(ruff_python_polyfill::Env {
        su: true,
        ..ruff_python_polyfill::Env::default()
    })
}
