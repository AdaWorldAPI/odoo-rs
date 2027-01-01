//! Which record a model adds to: the registry says it as Odoo's classes do, also of
//! a model whose class is not compiled.

use od_generated::{CLASSES, METHODS};
use od_orm::{Setup, Store};
use ruff_python_polyfill::{ops, Args, Ctx, Host, Value};

#[test]
fn the_registry_says_what_the_classes_do() {
    let registry = od_invoice::registry().expect("it is read");
    let store = Store::new(Setup {
        registry: registry.into(),
        ..Setup::default()
    });
    let ctx = Ctx::new(store.host(), METHODS, 12).with_classes(CLASSES);
    let (mut same, mut adding) = (0, 0);
    for class in METHODS.iter().filter(|m| m.name == "_inherits@get") {
        let Some(known) = store.model_attr(class.model, "_inherits") else {
            continue;
        };
        let records = Value::records(class.model, Vec::new(), store.env());
        let said = (class.f)(&ctx, Args::new().pos(records)).expect(class.model);
        assert!(
            ops::eq(&said, &known).expect(class.model),
            "{}: {said:?}, {known:?}",
            class.model
        );
        same += 1;
        adding += usize::from(known.truthy());
    }
    assert!(same > 80 && adding == 5, "{adding} of {same}");
    let other = store.model_attr("ir.attachment", "_inherits");
    assert!(!other.expect("it is known").truthy());
    assert!(store.model_attr("no.model", "_inherits").is_none());
}
