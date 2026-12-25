mod api;
mod bindings;
mod entrypoint;
mod packed_byte_array;
mod string;
mod sys;
mod variant;

use crate::godot::gdextension::api::GDExtensionApiHolder;
use crate::godot::imp::api::API;
pub use bindings::{ConverterState, GDClassImpl, WalkerState};
pub use packed_byte_array::PackedByteArray as GodotBufferImpl;
use std::ffi::c_void;
use std::process::abort;
use std::ptr;

pub fn alloc(size: usize) -> *mut u8 {
    let Some(api) = GDExtensionApiHolder::try_get(&API) else {
        return ptr::null_mut();
    };

    let ptr = unsafe { (api.interface.mem_alloc)(size) };
    ptr.cast::<u8>()
}

pub unsafe fn free(ptr: *mut u8) {
    let Some(api) = GDExtensionApiHolder::try_get(&API) else {
        abort()
    };

    unsafe { (api.interface.mem_free)(ptr.cast::<c_void>()) };
}

pub unsafe fn realloc(ptr: *mut u8, new_size: usize) -> *mut u8 {
    let Some(api) = GDExtensionApiHolder::try_get(&API) else {
        return ptr::null_mut();
    };

    let ptr = unsafe { (api.interface.mem_realloc)(ptr.cast::<c_void>(), new_size) };
    ptr.cast::<u8>()
}
