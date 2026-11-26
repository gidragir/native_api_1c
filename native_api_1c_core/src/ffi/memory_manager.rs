use std::{
    ffi::{c_ulong, c_void},
    fmt,
    ptr::{self, NonNull},
};

/// VTable for MemoryManager object, derived from Native API interface. See original
/// C++ implementation in [example project](https://its.1c.ru/db/files/1CITS/EXE/VNCOMPS/VNCOMPS.zip)
/// from 1C documentation
#[repr(C)]
pub(super) struct MemoryManagerVTable {
    pub(super) dtor: usize,
    #[cfg(target_family = "unix")]
    pub(super) dtor2: usize,
    pub(super) alloc_memory: unsafe extern "system" fn(
        &MemoryManager,
        *mut *mut c_void,
        c_ulong,
    ) -> bool,
    pub(super) free_memory:
        unsafe extern "system" fn(&MemoryManager, *mut *mut c_void),
}

/// MemoryManager object, used to allocate memory for the AddIn
#[repr(C)]
pub struct MemoryManager {
    pub(super) vptr: &'static MemoryManagerVTable,
}

/// The 1C memory manager could not provide the requested memory block
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllocationError;

impl fmt::Display for AllocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("1C memory manager failed to allocate memory")
    }
}

impl std::error::Error for AllocationError {}

impl MemoryManager {
    /// Safe wrapper around `alloc_memory` method of the MemoryManager object
    /// to allocate memory for byte array
    /// # Arguments
    /// * `size` - size of the memory block in bytes. At least one byte is
    ///   requested from the platform, which may refuse a zero-sized request
    /// # Returns
    /// `Result<NonNull<u8>, AllocationError>` - pointer to the allocated memory block
    pub fn alloc_blob(
        &self,
        size: usize,
    ) -> Result<NonNull<u8>, AllocationError> {
        let bytes = c_ulong::try_from(size).map_err(|_| AllocationError)?;
        self.alloc_bytes(bytes).map(NonNull::cast)
    }

    /// Safe wrapper around `alloc_memory` method of the MemoryManager object
    /// to allocate memory for UTF-16 string
    /// # Arguments
    /// * `size` - size of the string in UTF-16 code units. At least one byte
    ///   is requested from the platform, which may refuse a zero-sized
    ///   request; for `size == 0` the block holds no code unit, so nothing may
    ///   be read from or written to it
    /// # Returns
    /// `Result<NonNull<u16>, AllocationError>` - pointer to the allocated memory block
    pub fn alloc_str(
        &self,
        size: usize,
    ) -> Result<NonNull<u16>, AllocationError> {
        let bytes = size
            .checked_mul(size_of::<u16>())
            .and_then(|bytes| c_ulong::try_from(bytes).ok())
            .ok_or(AllocationError)?;
        self.alloc_bytes(bytes).map(NonNull::cast)
    }

    fn alloc_bytes(
        &self,
        bytes: c_ulong,
    ) -> Result<NonNull<c_void>, AllocationError> {
        // an empty string or blob still needs a block of its own
        let bytes = bytes.max(1);
        let mut ptr = ptr::null_mut::<c_void>();
        // SAFETY: `self` is a memory manager provided by the platform, so its
        // vtable matches `IMemoryManager`; `ptr` is a writable out-pointer
        let allocated =
            unsafe { (self.vptr.alloc_memory)(self, &mut ptr, bytes) };
        if !allocated {
            return Err(AllocationError);
        }
        NonNull::new(ptr).ok_or(AllocationError)
    }

    /// Releases a block owned by the platform memory manager. `ptr` must hold
    /// a block allocated by this manager that has not been freed yet.
    pub fn free_memory(&self, ptr: &mut *mut c_void) {
        // SAFETY: `self` is a memory manager provided by the platform, so its
        // vtable matches `IMemoryManager`; `ptr` is a valid in-out pointer.
        // The caller passes a live block of this manager.
        unsafe {
            (self.vptr.free_memory)(self, ptr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AllocationError;
    use crate::ffi::test_harness::MockMemoryManager;

    #[test]
    fn test_allocation_error_is_std_error() {
        fn assert_traits<
            E: std::error::Error + Copy + Eq + Send + Sync + 'static,
        >() {
        }
        assert_traits::<AllocationError>();
        assert!(!AllocationError.to_string().is_empty());
    }

    #[test]
    fn test_alloc_blob_allocates_exact_size_not_double() {
        let memory = MockMemoryManager::new();

        assert!(memory.manager().alloc_blob(10).is_ok());
        assert_eq!(memory.requested_sizes(), vec![10]);

        assert!(memory.manager().alloc_str(5).is_ok());
        assert_eq!(memory.requested_sizes(), vec![10, 10]);

        // sizes that cannot be expressed in bytes never reach the platform
        assert!(memory.manager().alloc_str(usize::MAX).is_err());
        assert!(memory.manager().alloc_str(usize::MAX / 2 + 1).is_err());
        assert_eq!(memory.requested_sizes(), vec![10, 10]);
    }

    #[test]
    fn test_empty_alloc_requests_one_byte() {
        let memory = MockMemoryManager::new();

        assert!(memory.manager().alloc_blob(0).is_ok());
        assert!(memory.manager().alloc_str(0).is_ok());
        assert_eq!(memory.requested_sizes(), vec![1, 1]);
    }

    #[test]
    fn test_alloc_reports_platform_failure() {
        let memory = MockMemoryManager::new();

        memory.set_fail_next(true);
        assert!(memory.manager().alloc_blob(1).is_err());
        memory.set_fail_next(true);
        assert!(memory.manager().alloc_str(1).is_err());
        assert_eq!(memory.live_allocations(), 0);
    }
}
