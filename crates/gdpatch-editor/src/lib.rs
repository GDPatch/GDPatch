#![deny(unsafe_op_in_unsafe_fn)]

use std::cell::RefCell;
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

#[derive(Debug)]
struct ExportedThings {
    something: RefCell<Option<String>>,
}

#[gobbind]
impl ExportedThings {
    fn test_fn(&self, x: i64, y: GodotBuffer) -> i64 {
        let mut guard = self.something.borrow_mut();
        *guard = Some(format!("{y:?} {x}"));
        drop(guard);
        
        x + 10
    }
    
    fn balls(&self) -> String {
        let guard = self.something.borrow();
        
        match &*guard {
            None => "<null>".to_string(),
            Some(s) => s.clone(),
        }
    }
}

impl GodotClass for ExportedThings {
    const NAME: &str = "ExportedThings";

    fn new() -> Self {
        ExportedThings {
            something: RefCell::new(None),
        }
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
    class.add_function(ExportedThings::balls);
}
