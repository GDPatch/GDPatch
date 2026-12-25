use crate::godot::gdextension::api::API;
use std::fmt::{Debug, Formatter};
use std::mem::MaybeUninit;

// NOTE: this type should ideally be an `extern type` but they're still unstable - it could be 24
// or 40 bytes depending on if the editor was compiled as single or double precision. By only ever
// working with it behind a pointer we can avoid the need to know the real size or alignment.
#[repr(transparent)]
pub struct GDExtensionVariant(!);

impl GDExtensionVariant {
    pub unsafe fn nil_into(place: *mut MaybeUninit<GDExtensionVariant>) {
        unsafe {
            (API.interface.variant_new_nil)(place);
        }
    }
}

impl Debug for GDExtensionVariant {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GDExtensionVariant").finish_non_exhaustive()
    }
}
