//! Safe wrappers for GDExtension string types.

use crate::godot::gdextension::api::API;
use crate::godot::gdextension::sys::GDExtensionTypePtr;
use std::mem::MaybeUninit;

#[repr(C)]
#[derive(Debug)]
pub struct GDExtensionString(*const ());

impl From<&str> for GDExtensionString {
    fn from(value: &str) -> Self {
        let mut result = MaybeUninit::uninit();

        unsafe {
            (API.interface.string_new_with_utf8_chars_and_len)(
                &mut result,
                value.as_ptr() as *const _,
                value.len() as i64,
            );

            result.assume_init()
        }
    }
}

impl Drop for GDExtensionString {
    fn drop(&mut self) {
        unsafe { (API.destruct_string)(&raw mut *self as GDExtensionTypePtr) }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct GDExtensionStringName(*const ());

impl From<&str> for GDExtensionStringName {
    fn from(value: &str) -> Self {
        (&GDExtensionString::from(value)).into()
    }
}

impl From<&GDExtensionString> for GDExtensionStringName {
    fn from(value: &GDExtensionString) -> Self {
        let mut result = MaybeUninit::uninit();
        let args = [&raw const *value];

        unsafe {
            (API.construct_string_name_from_string)(&raw mut result as _, &raw const args as _);
            result.assume_init()
        }
    }
}

impl Drop for GDExtensionStringName {
    fn drop(&mut self) {
        unsafe { (API.destruct_string_name)(&raw mut *self as GDExtensionTypePtr) }
    }
}
