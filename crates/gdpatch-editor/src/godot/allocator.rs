use crate::godot::imp;
use std::alloc::{AllocError, Allocator, Layout};
use std::ptr::NonNull;

#[derive(Debug, Copy, Clone)]
pub struct GodotAllocator;

const MIN_ALIGN: usize = if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
    16
} else {
    panic!("unsupported architecture");
};

// Header containing a pointer to the start of an allocated block.
// SAFETY: Size and alignment must be <= `MIN_ALIGN`.
#[repr(C)]
struct Header(NonNull<u8>);

const _: () = {
    if size_of::<Header>() > MIN_ALIGN {
        panic!("header is too large");
    }

    if align_of::<Header>() > MIN_ALIGN {
        panic!("header alignment is too high");
    }
};

unsafe impl Allocator for GodotAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let align = layout.align();

        let total_length = if align <= MIN_ALIGN {
            layout.size()
        } else {
            // Allocate extra padding in order to be able to satisfy the alignment.
            // This addition does not overflow due to `Layout` type invariants,
            // `size()` is at most `isize::MAX` while
            // `align()` is at most `1 << (bits in usize - 2)` if `size()` is non-zero.
            layout.align() + layout.size()
        };

        let ptr = imp::alloc(total_length);
        let ptr = NonNull::new(ptr).ok_or(AllocError)?;

        // SAFETY: Guaranteed by Layout::align.
        // This hint is technically redundant, but currently LLVM needs this explicit hint to
        // optimize out a panic path inside align_offset.
        unsafe {
            core::hint::assert_unchecked(layout.align().is_power_of_two());
        }

        let aligned = if align <= MIN_ALIGN {
            debug_assert_eq!(ptr.as_ptr().addr() & (align - 1), 0);
            ptr
        } else {
            // Create a correctly aligned pointer offset from the start of the allocated block,
            // and write a header before it.

            let offset = ptr.as_ptr().wrapping_add(1).align_offset(layout.align()) + 1;

            // SAFETY: `MIN_ALIGN` <= `offset` <= `layout.align()` and the size of the allocated
            // block is `layout.align() + layout.size()`. `aligned` will thus be a correctly aligned
            // pointer inside the allocated block with at least `layout.size()` bytes after it and at
            // least `MIN_ALIGN` bytes of padding before it.
            let aligned = unsafe { ptr.add(offset) };

            // SAFETY: Because the size and alignment of a header is <= `MIN_ALIGN` and `aligned`
            // is aligned to at least `MIN_ALIGN` and has at least `MIN_ALIGN` bytes of padding before
            // it, it is safe to write a header directly before it.
            unsafe { aligned.cast::<Header>().sub(1).write(Header(ptr)) };

            // SAFETY: The returned pointer does not point to the start of an allocated block,
            // but there is a header readable directly before it containing the location of the start
            // of the block.
            aligned
        };

        let slice = NonNull::slice_from_raw_parts(aligned, layout.size());
        Ok(slice)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        let block = {
            if layout.align() <= MIN_ALIGN {
                ptr
            } else {
                // The location of the start of the block is stored in the padding before `ptr`.

                // SAFETY: Because of the contract of `System`, `ptr` is guaranteed to be non-null
                // and have a header readable directly before it.
                let header = unsafe { ptr.cast::<Header>().sub(1).read() };

                // Always deallocate using the provenance that was passed to us, not what we stored in
                // the header. The passed-in provenance may be protected, for example because it is from
                // a Box argument to mem::drop.
                ptr.with_addr(header.0.addr())
            }
        };

        // SAFETY: `heap` is a non-null handle returned by `GetProcessHeap`,
        // `block` is a pointer to the start of an allocated block.
        unsafe { imp::free(block.as_ptr()) };
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        Ok(
            if old_layout.align() <= MIN_ALIGN && new_layout.align() <= MIN_ALIGN {
                // SAFETY: `heap` is a non-null handle returned by `GetProcessHeap`,
                // `ptr` is a pointer to the start of an allocated block.
                // The returned pointer points to the start of an allocated block.
                let ptr = unsafe { imp::realloc(ptr.as_ptr(), new_layout.size()) };

                let ptr = NonNull::new(ptr).ok_or(AllocError)?;
                debug_assert_eq!(ptr.as_ptr().addr() & (new_layout.align() - 1), 0);

                NonNull::slice_from_raw_parts(ptr, new_layout.size())
            } else {
                let new_ptr = self.allocate(new_layout)?;

                unsafe {
                    ptr.copy_to_nonoverlapping(new_ptr.cast::<u8>(), old_layout.size());
                }

                unsafe {
                    self.deallocate(ptr, old_layout);
                }

                new_ptr
            },
        )
    }
}
