use crate::godot::imp;
use std::ops::{Deref, DerefMut};
use std::slice;

/// A reference-counted, copy-on-write byte buffer in Godot owned memory.
#[derive(Debug, Clone)]
#[repr(transparent)]
pub struct GodotBuffer(pub(crate) imp::GodotBufferImpl);

impl GodotBuffer {
    /// Creates a new, empty buffer.
    pub fn new() -> Self {
        Self(imp::GodotBufferImpl::new())
    }

    /// Returns the length of this buffer.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns whether this buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // TODO: doc this (do we guarantee memory will be initialized?)
    pub fn resize(&mut self, new_size: usize) {
        self.0.resize(new_size)
    }

    /// Returns a pointer to the contents of this buffer. May return null if `len` is zero.
    pub fn as_ptr(&self) -> *const u8 {
        self.0.as_ptr()
    }

    /// Returns a mutable pointer to the contents of this buffer. May return null if `len` is zero.
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.0.as_mut_ptr()
    }
}

impl Default for GodotBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for GodotBuffer {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        let length = self.len();

        if length == 0 {
            &[]
        } else {
            unsafe { slice::from_raw_parts(self.as_ptr(), length) }
        }
    }
}

impl DerefMut for GodotBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let length = self.len();

        if length == 0 {
            &mut []
        } else {
            unsafe { slice::from_raw_parts_mut(self.as_mut_ptr(), length) }
        }
    }
}
