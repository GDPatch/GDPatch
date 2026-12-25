use crate::godot::gdextension::api::API;
use crate::godot::gdextension::sys::{
    GDExtensionConstTypePtr, GDExtensionInt, GDExtensionType, GDExtensionTypePtr,
    GDExtensionUninitializedTypePtr, GDExtensionVariantType,
};
use crate::godot::gdextension::variant::GDExtensionVariant;
use std::ffi::c_int;
use std::fmt::{Debug, Formatter};
use std::mem::MaybeUninit;
use std::ptr;

/// Safe wrapper for Godot's `PackedByteArray` type (a reference-counted copy-on-write buffer).
#[repr(C, align(8))]
pub struct PackedByteArray([MaybeUninit<u8>; size_of::<*const ()>() * 2]);

const _: () = {
    if size_of::<PackedByteArray>() != size_of::<*const ()>() * 2 {
        panic!("PackedArray size is wrong");
    }
};

impl PackedByteArray {
    /// Returns a new, empty `PackedByteArray`.
    pub fn new() -> Self {
        let mut result = MaybeUninit::zeroed();

        unsafe {
            (API.construct_packed_byte_array)(
                &raw mut result as GDExtensionUninitializedTypePtr,
                ptr::null(),
            );

            result.assume_init()
        }
    }

    /// Returns the length of this array.
    pub fn len(&self) -> usize {
        let built_in_methods = API.built_in_methods();
        let mut length: GDExtensionInt = 0;

        unsafe {
            (built_in_methods.packed_byte_array_size)(
                &raw const *self as GDExtensionTypePtr,
                ptr::null(),
                &raw mut length as GDExtensionUninitializedTypePtr,
                0,
            )
        };
        length as usize
    }

    /// Resizes this array, filling new elements with zeroes.
    pub fn resize(&mut self, new_size: usize) {
        let built_in_methods = API.built_in_methods();

        let new_size = new_size as GDExtensionInt;
        let arguments = [&raw const new_size as GDExtensionConstTypePtr];
        let mut error: GDExtensionInt = 0;

        unsafe {
            // TODO: error handling lmfao
            (built_in_methods.resize_packed_byte_array)(
                &raw mut *self as GDExtensionTypePtr,
                arguments.as_ptr(),
                &raw mut error as GDExtensionUninitializedTypePtr,
                arguments.len() as c_int,
            )
        };
    }

    /// Returns a pointer to the backing data of this array.
    pub fn as_ptr(&self) -> *const u8 {
        unsafe {
            (API.interface.packed_byte_array_operator_index_const)(
                &raw const *self as GDExtensionTypePtr,
                0,
            )
        }
    }

    /// Returns a mutable pointer to the backing data of this array. If the buffer is shared a copy
    /// will occur.
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        unsafe {
            (API.interface.packed_byte_array_operator_index)(
                &raw mut *self as GDExtensionTypePtr,
                0,
            )
        }
    }
}

impl GDExtensionType for PackedByteArray {
    const VARIANT_TYPE: GDExtensionVariantType = GDExtensionVariantType::PackedByteArray;

    fn from_variant(variant: &GDExtensionVariant) -> Self {
        let mut result = MaybeUninit::uninit();

        unsafe {
            (API.construct_packed_byte_array_from_variant)(
                &raw mut result as GDExtensionUninitializedTypePtr,
                variant,
            );

            result.assume_init()
        }
    }

    fn to_variant(&self) -> GDExtensionVariant {
        let mut result = MaybeUninit::uninit();

        unsafe {
            (API.construct_variant_from_packed_byte_array)(
                &mut result,
                &raw const *self as GDExtensionConstTypePtr,
            );

            result.assume_init()
        }
    }
}

impl Drop for PackedByteArray {
    fn drop(&mut self) {
        unsafe {
            (API.destruct_packed_byte_array)(&raw mut *self as GDExtensionTypePtr);
        }
    }
}

impl Clone for PackedByteArray {
    fn clone(&self) -> Self {
        let mut result = MaybeUninit::uninit();
        let args = [&raw const *self as GDExtensionTypePtr];

        unsafe {
            (API.construct_packed_byte_array_from_packed_byte_array)(
                &raw mut result as GDExtensionUninitializedTypePtr,
                &raw const args as _,
            );

            result.assume_init()
        }
    }
}

impl Debug for PackedByteArray {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PackedByteArray").finish_non_exhaustive()
    }
}
