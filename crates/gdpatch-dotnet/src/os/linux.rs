use retour::static_detour;
use std::{
    ffi::{CStr, c_char, c_void},
    sync::OnceLock,
};

use crate::hook::{HostfxrDelegateType, HostfxrGetRuntimeDelegateFn};

static_detour! {
    static DlsymHook: fn(*mut c_void, *const c_char) -> *mut c_void;
}

static GET_RUNTIME_DELEGATE_ORIGINAL: OnceLock<HostfxrGetRuntimeDelegateFn> = OnceLock::new();

fn hostfxr_get_runtime_delegate_detour(
    host_context_handle: *const c_void,
    r#type: HostfxrDelegateType,
    delegate: *mut *const c_void,
) -> i32 {
    crate::hook::hostfxr_get_runtime_delegate_detour(
        host_context_handle,
        r#type,
        delegate,
        *GET_RUNTIME_DELEGATE_ORIGINAL
            .get()
            .expect("original function to be initialized"),
    )
}

fn dlsym_detour(handle: *mut c_void, symbol: *const c_char) -> *mut c_void {
    let result = DlsymHook.call(handle, symbol);

    let symbol_str = unsafe { CStr::from_ptr(symbol) };
    if let Ok(symbol_str) = symbol_str.to_str()
        && symbol_str == "hostfxr_get_runtime_delegate"
    {
        // FIXME: types
        unsafe {
            #[allow(clippy::missing_transmute_annotations)]
            GET_RUNTIME_DELEGATE_ORIGINAL
                .set(std::mem::transmute::<_, _>(result))
                .ok();

            return hostfxr_get_runtime_delegate_detour as _;
        }
    }

    result
}

pub fn init() -> crate::Result<()> {
    unsafe {
        let dlsym = libc::dlsym(libc::RTLD_NEXT, c"dlsym".as_ptr());
        DlsymHook
            .initialize(
                // FIXME: types
                #[allow(clippy::missing_transmute_annotations)]
                std::mem::transmute::<_, _>(dlsym),
                dlsym_detour,
            )
            .map_err(|_| crate::Error::Hook)?;
        DlsymHook.enable().map_err(|_| crate::Error::Hook)?;
    }

    Ok(())
}
