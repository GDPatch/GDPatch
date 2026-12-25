#![deny(unsafe_op_in_unsafe_fn)]

use crate::godot::{GodotBuffer, RawGDClass};
use gobbind::gobbind;

pub mod godot;
mod hash;

// See godot/gdextension/entrypoint.rs for the `#[export_name]`d entrypoint that calls these.

/// Global data tied to the lifetime of the extension.
#[derive(Debug, Default)]
pub(crate) struct ExtensionUserData {
    ffi_class: Option<RawGDClass>,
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

pub(crate) fn initialize(userdata: &mut ExtensionUserData) {
    println!("meow");

    let class = RawGDClass::new("GDPatchFFI");
    userdata.ffi_class = Some(class);
}

pub(crate) fn deinitialize(_userdata: ExtensionUserData) {
    println!("bye meow");
}
