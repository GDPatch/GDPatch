use crate::godot::gdextension::packed_byte_array::PackedByteArray;
use crate::godot::gdextension::string::{GDExtensionString, GDExtensionStringName};
use crate::godot::gdextension::sys::{
    GDExtensionClassLibraryPtr, GDExtensionInterface, GDExtensionInterfaceUnknown,
    GDExtensionPtrBuiltInMethod, GDExtensionPtrConstructor, GDExtensionPtrDestructor,
    GDExtensionTypeFromVariantConstructorFunc, GDExtensionVariantFromTypeConstructorFunc,
    GDExtensionVariantType,
};
use std::ops::Deref;
use std::sync::OnceLock;

pub(super) struct GDExtensionApiHolder(OnceLock<GDExtensionApi>);

impl GDExtensionApiHolder {
    pub fn try_get(this: &GDExtensionApiHolder) -> Option<&GDExtensionApi> {
        this.0.get()
    }
}

pub(super) static API: GDExtensionApiHolder = GDExtensionApiHolder(OnceLock::new());

impl Deref for GDExtensionApiHolder {
    type Target = GDExtensionApi;

    fn deref(&self) -> &Self::Target {
        self.0.get().expect("API should have been initialized")
    }
}

/// Wrapper for the GDExtension API to store additional function pointers and strings.
#[derive(Debug)]
#[non_exhaustive]
pub struct GDExtensionApi {
    pub library: GDExtensionClassLibraryPtr,
    pub interface: GDExtensionInterface,

    pub construct_int_from_variant: GDExtensionTypeFromVariantConstructorFunc,
    pub construct_variant_from_int: GDExtensionVariantFromTypeConstructorFunc,

    pub construct_string_name_from_string: GDExtensionPtrConstructor,
    pub destruct_string_name: GDExtensionPtrDestructor,

    pub destruct_string: GDExtensionPtrDestructor,

    pub construct_packed_byte_array: GDExtensionPtrConstructor,
    pub construct_packed_byte_array_from_packed_byte_array: GDExtensionPtrConstructor,
    pub destruct_packed_byte_array: GDExtensionPtrDestructor,
    pub construct_packed_byte_array_from_variant: GDExtensionTypeFromVariantConstructorFunc,
    pub construct_variant_from_packed_byte_array: GDExtensionVariantFromTypeConstructorFunc,

    built_in_methods: OnceLock<GDExtensionBuiltInMethods>,
    strings: OnceLock<GDExtensionStrings>,
}

unsafe impl Send for GDExtensionApi {}
unsafe impl Sync for GDExtensionApi {}

// https://github.com/godotengine/godot/blob/4.0-stable/core/variant/variant_construct.cpp#L58
const CONSTRUCT_PACKED_BYTE_ARRAY_IDX: i32 = 0;
const CONSTRUCT_PACKED_BYTE_ARRAY_FROM_PACKED_BYTE_ARRAY_IDX: i32 = 1;

const CONSTRUCT_STRING_NAME_FROM_STRING_IDX: i32 = 2;

impl GDExtensionApi {
    unsafe fn resolve(
        interface: GDExtensionInterface,
        library: GDExtensionClassLibraryPtr,
    ) -> Self {
        let construct_int_from_variant = unsafe {
            (interface.get_variant_to_type_constructor)(GDExtensionVariantType::Int)
                .expect("missing variant to type converter")
        };

        let construct_variant_from_int = unsafe {
            (interface.get_variant_from_type_constructor)(GDExtensionVariantType::Int)
                .expect("missing type to variant converter")
        };

        let construct_string_name_from_string = unsafe {
            (interface.variant_get_ptr_constructor)(
                GDExtensionVariantType::StringName,
                CONSTRUCT_STRING_NAME_FROM_STRING_IDX,
            )
            .expect("missing constructor")
        };

        let destruct_string_name = unsafe {
            (interface.variant_get_ptr_destructor)(GDExtensionVariantType::StringName)
                .expect("missing destructor")
        };

        let destruct_string = unsafe {
            (interface.variant_get_ptr_destructor)(GDExtensionVariantType::String)
                .expect("missing destructor")
        };

        let construct_packed_byte_array = unsafe {
            (interface.variant_get_ptr_constructor)(
                GDExtensionVariantType::PackedByteArray,
                CONSTRUCT_PACKED_BYTE_ARRAY_IDX,
            )
            .expect("missing constructor")
        };

        let construct_packed_byte_array_from_packed_byte_array = unsafe {
            (interface.variant_get_ptr_constructor)(
                GDExtensionVariantType::PackedByteArray,
                CONSTRUCT_PACKED_BYTE_ARRAY_FROM_PACKED_BYTE_ARRAY_IDX,
            )
            .expect("missing constructor")
        };

        let destruct_packed_byte_array = unsafe {
            (interface.variant_get_ptr_destructor)(GDExtensionVariantType::PackedByteArray)
                .expect("missing destructor")
        };

        let construct_packed_byte_array_from_variant = unsafe {
            (interface.get_variant_to_type_constructor)(GDExtensionVariantType::PackedByteArray)
                .expect("missing variant to type constructor")
        };

        let construct_variant_from_packed_byte_array = unsafe {
            (interface.get_variant_from_type_constructor)(GDExtensionVariantType::PackedByteArray)
                .expect("missing variant from type constructor")
        };

        Self {
            library,
            interface,

            construct_int_from_variant,
            construct_variant_from_int,

            construct_string_name_from_string,
            destruct_string_name,

            destruct_string,

            construct_packed_byte_array,
            construct_packed_byte_array_from_packed_byte_array,
            destruct_packed_byte_array,
            construct_packed_byte_array_from_variant,
            construct_variant_from_packed_byte_array,

            built_in_methods: OnceLock::new(),
            strings: OnceLock::new(),
        }
    }

    pub fn built_in_methods(&self) -> &GDExtensionBuiltInMethods {
        self.built_in_methods
            .get()
            .expect("built in methods should have been initialized")
    }

    pub fn strings(&self) -> &GDExtensionStrings {
        self.strings
            .get()
            .expect("strings should have been initialized")
    }
}

#[derive(Debug)]
pub struct GDExtensionBuiltInMethods {
    pub resize_packed_byte_array: GDExtensionPtrBuiltInMethod,
    pub packed_byte_array_size: GDExtensionPtrBuiltInMethod,
}

impl GDExtensionBuiltInMethods {
    unsafe fn resolve() -> Self {
        let resize_packed_byte_array = unsafe {
            API.interface
                .lookup_built_in_method::<PackedByteArray>(
                    false,
                    false,
                    false,
                    "resize",
                    Some(GDExtensionVariantType::Int),
                    &[GDExtensionVariantType::Int],
                )
                .expect("missing PackedByteArray::resize")
        };

        let packed_byte_array_size = unsafe {
            API.interface
                .lookup_built_in_method::<PackedByteArray>(
                    true,
                    false,
                    false,
                    "size",
                    Some(GDExtensionVariantType::Int),
                    &[],
                )
                .expect("missing PackedByteArray::size")
        };

        Self {
            resize_packed_byte_array,
            packed_byte_array_size,
        }
    }
}

#[derive(Debug)]
pub struct GDExtensionStrings {
    pub empty: GDExtensionString,
    pub empty_name: GDExtensionStringName,
    pub object: GDExtensionStringName,
}

impl GDExtensionStrings {
    unsafe fn resolve() -> Self {
        Self {
            empty: "".into(),
            empty_name: "".into(),
            object: "Object".into(),
        }
    }
}

pub unsafe fn setup_api(
    unknown_interface: GDExtensionInterfaceUnknown,
    library: GDExtensionClassLibraryPtr,
) {
    let interface = unsafe { unknown_interface.resolve() };
    let api = unsafe { GDExtensionApi::resolve(interface, library) };
    API.0.set(api).expect("API should only be initialized once");

    let strings = unsafe { GDExtensionStrings::resolve() };
    API.strings
        .set(strings)
        .expect("strings should only be initialized once");

    // Built-in methods are initialized after the API global, as resolving built-in methods requires use of the API global to construct strings.
    let built_in_methods = unsafe { GDExtensionBuiltInMethods::resolve() };
    API.built_in_methods
        .set(built_in_methods)
        .expect("built in methods should only be initialized once");
}
