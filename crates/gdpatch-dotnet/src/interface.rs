#[repr(C)]
pub struct GDPatchDotnetString {
    ptr: *const u8,
    length: u64,
}

impl From<String> for GDPatchDotnetString {
    fn from(value: String) -> Self {
        let ptr = Box::leak(value.into_bytes().into_boxed_slice());

        Self {
            ptr: ptr.as_ptr(),
            length: ptr.len() as u64,
        }
    }
}

impl GDPatchDotnetString {
    pub(crate) unsafe extern "C" fn create(ptr: *const u8, len: u64) -> *mut GDPatchDotnetString {
        let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
        let str = unsafe { str::from_utf8_unchecked(slice) };
        let string = GDPatchDotnetString::from(str.to_string());
        Box::leak(Box::new(string))
    }

    pub(crate) unsafe extern "C" fn free(ptr: *mut GDPatchDotnetString) {
        let string = unsafe { Box::from_raw(ptr) };
        let slice = unsafe { std::slice::from_raw_parts(string.ptr, string.length as usize) };
        let r#box: Box<[u8]> = Box::from(slice);

        drop(r#box);
        drop(string);
    }

    pub fn as_str(&self) -> &str {
        let slice = unsafe { std::slice::from_raw_parts(self.ptr, self.length as usize) };
        unsafe { str::from_utf8_unchecked(slice) }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct GDPatchDotnetInterface {
    process_ipc:
        Option<unsafe extern "C" fn(str: *mut GDPatchDotnetString) -> *mut GDPatchDotnetString>,
    create_string:
        Option<unsafe extern "C" fn(ptr: *const u8, len: u64) -> *mut GDPatchDotnetString>,
    free_string: Option<unsafe extern "C" fn(ptr: *mut GDPatchDotnetString)>,
}

impl GDPatchDotnetInterface {
    pub fn new(
        process_ipc: unsafe extern "C" fn(
            str: *mut GDPatchDotnetString,
        ) -> *mut GDPatchDotnetString,
    ) -> Self {
        GDPatchDotnetInterface {
            process_ipc: Some(process_ipc),
            create_string: Some(GDPatchDotnetString::create),
            free_string: Some(GDPatchDotnetString::free),
        }
    }
}
