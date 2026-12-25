use crate::godot::gdextension::api::API;
use std::mem::MaybeUninit;

#[repr(C, align(8))] // data field is alignas(8)
#[derive(Debug)]
pub struct GDExtensionVariant([MaybeUninit<u8>; GDExtensionVariant::SIZE]);

impl GDExtensionVariant {
    const SIZE: usize = const {
        if cfg!(feature = "double-precision") {
            40
        } else {
            24
        }
    };

    pub fn new() -> Self {
        let mut result = MaybeUninit::uninit();

        unsafe {
            (API.interface.variant_new_nil)(&mut result);
            result.assume_init()
        }
    }
}

impl Default for GDExtensionVariant {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for GDExtensionVariant {
    fn drop(&mut self) {
        unsafe {
            (API.interface.variant_destroy)(self);
        }
    }
}
