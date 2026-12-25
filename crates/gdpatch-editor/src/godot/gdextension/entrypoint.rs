//! GDExtension entrypoint and global state.

use crate::ExtensionUserData;
use crate::godot::gdextension::api::setup_api;
use crate::godot::gdextension::sys::{
    GDExtensionClassLibraryPtr, GDExtensionInitialization, GDExtensionInitializationLevel,
    GDExtensionInterfaceUnknown,
};
use std::ffi::c_void;

#[unsafe(no_mangle)]
unsafe extern "C" fn gdpatch_editor_init(
    unknown_interface: GDExtensionInterfaceUnknown,
    library: GDExtensionClassLibraryPtr,
    initialization: *mut GDExtensionInitialization,
) -> bool {
    unsafe {
        setup_api(unknown_interface, library);
    }

    let initialization = unsafe { initialization.as_mut_unchecked() };
    initialization.minimum_initialization_level = GDExtensionInitializationLevel::Scene;
    initialization.initialize = Some(initialize);
    initialization.deinitialize = Some(deinitialize);

    let userdata = Box::new(ExtensionUserData::default());
    initialization.userdata = Box::into_raw(userdata).cast::<c_void>();

    true
}

unsafe extern "C" fn initialize(userdata: *mut c_void, level: GDExtensionInitializationLevel) {
    if level != GDExtensionInitializationLevel::Scene {
        return;
    }

    let userdata = unsafe { userdata.cast::<ExtensionUserData>().as_mut_unchecked() };
    crate::initialize(userdata);
}

unsafe extern "C" fn deinitialize(userdata: *mut c_void, level: GDExtensionInitializationLevel) {
    if level == GDExtensionInitializationLevel::Scene {
        let userdata = unsafe { userdata.cast::<ExtensionUserData>().read() };
        crate::deinitialize(userdata);
    }
}
