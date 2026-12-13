//! One IO vector: base pointer plus length, the estate-neutral
//! replacement for `libc::iovec` (which does not exist on wasm).

/// A single IO vector for vectored operations.
///
/// `#[repr(C)]` with the same field order as `libc::iovec` (pointer,
/// then length), so engines may pass a `Box<[IoVec]>` to the kernel
/// after a size check instead of copying. Construction is safe; the
/// *engine* that dereferences it owns the safety contract (the memory
/// must stay valid until the completion).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct IoVec {
    ptr: *mut u8,
    len: usize,
}

impl IoVec {
    /// Builds an IO vector over `len` bytes at `ptr`.
    #[must_use]
    pub fn new(ptr: *mut u8, len: usize) -> Self {
        Self { ptr, len }
    }

    /// The base pointer.
    #[must_use]
    pub fn as_ptr(&self) -> *mut u8 {
        self.ptr
    }

    /// The length in bytes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when the vector is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
