#![deny(unsafe_op_in_unsafe_fn)]

use crate::bindings::{GodotBinder, GodotClass, RuntimeBinder};
use crate::godot::{GodotBuffer, RawGDClass};
use gobbind::gobbind;
use std::rc::Rc;

pub mod bindings;
pub mod godot;
mod hash;
mod type_id;

/// Global data tied to the lifetime of the extension.
#[derive(Debug, Default)]
pub(crate) struct ExtensionUserData {
    ffi_class: Option<Rc<RawGDClass>>,
}

struct ExportedThings;

#[gobbind]
impl ExportedThings {
    fn test_fn(x: i64, y: GodotBuffer) -> i64 {
        println!("x = {x}");
        println!("y = {:?}", &*y);
        x + 10
    }
}

impl GodotClass for ExportedThings {
    const NAME: &str = "ExportedThings";

    fn new() -> Self {
        ExportedThings
    }
}

// See godot/gdextension/entrypoint.rs for the `#[export_name]`d entrypoint that calls these.
pub(crate) fn initialize(userdata: &mut ExtensionUserData) {
    println!("meow");

    let class = Rc::new(RawGDClass::new("GDPatchFFI"));
    userdata.ffi_class = Some(class.clone());

    let mut binder = RuntimeBinder::new(class);
    register_classes(&mut binder);
}

pub(crate) fn deinitialize(_userdata: ExtensionUserData) {
    println!("bye meow");
}

pub fn register_classes(binder: &mut impl GodotBinder) {
    let mut class = binder.expose::<ExportedThings>();
    class.add_function(ExportedThings::test_fn);
}
