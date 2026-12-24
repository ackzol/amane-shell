
use core::ffi::c_void;
use core::ptr::NonNull;

use rustix::io::Errno;
use rustix::mm::{mmap_anonymous, munmap, MapFlags, ProtFlags};

#[derive(Debug, thiserror::Error)]
pub enum MapError {
    #[error("memory mapping length cannot be zero")]
    ZeroLength,

    #[error("memory mapping failed: {0}")]
    Os(#[from] Errno),

    #[error("memory mapping returned a null pointer")]
    NullAddress,
}

/// Owns an anonymous memory mapping.
///
/// The mapping is private to this process and is not file-backed.
pub struct MappedRegion {
    ptr: NonNull<u8>,
    len: usize,
}

impl MappedRegion {
    pub fn new(len: usize) -> Result<Self, MapError> {
        if len == 0 {
            return Err(MapError::ZeroLength);
        }

        let ptr = unsafe {
            mmap_anonymous(
                core::ptr::null_mut(),
                len,
                ProtFlags::READ | ProtFlags::WRITE,
                MapFlags::PRIVATE,
            )?
        };

        let ptr = NonNull::new(ptr.cast::<u8>())
            .ok_or(MapError::NullAddress)?;

        Ok(Self { ptr, len })
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }

    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(self.ptr.as_ptr(), self.len)
        }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe {
            core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len)
        }
    }

    pub fn fill(&mut self, value: u8) {
        self.as_mut_slice().fill(value);
    }
}

impl Drop for MappedRegion {
    fn drop(&mut self) {
        // The mapping is released exactly once by its owner.
        let _ = unsafe {
            munmap(self.ptr.as_ptr().cast::<c_void>(), self.len)
        };
    }
}

impl core::fmt::Debug for MappedRegion {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MappedRegion")
            .field("len", &self.len)
            .finish_non_exhaustive()
    }
}
