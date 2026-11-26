use std::ffi::c_long;

use super::{
    connection::Connection, memory_manager::MemoryManager, offset,
    panic::catch_ffi,
};
use crate::interface::AddInWrapper;

type This<T> = super::This<{ offset::INIT_DONE }, T>;

#[repr(C)]
pub struct InitDoneBaseVTable<T: AddInWrapper + 'static> {
    pub(super) dtor: usize,
    #[cfg(target_family = "unix")]
    pub(super) dtor2: usize,
    pub(super) init:
        unsafe extern "system" fn(*mut This<T>, *const Connection) -> bool,
    pub(super) set_mem_manager:
        unsafe extern "system" fn(*mut This<T>, *const MemoryManager) -> bool,
    pub(super) get_info: unsafe extern "system" fn(*mut This<T>) -> c_long,
    pub(super) done: unsafe extern "system" fn(*mut This<T>),
}

/// # Safety
/// `this` must be null or the `IInitDoneBase` pointer of a live component;
/// `interface` must be null or a connection that outlives the component
unsafe extern "system" fn init<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    interface: *const Connection,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        // SAFETY: the platform keeps the connection alive for as long as
        // the component exists
        let Some(interface) = (unsafe { interface.as_ref() }) else {
            return false;
        };
        component.addin.init(interface)
    })
}

/// # Safety
/// `this` must be null or the `IInitDoneBase` pointer of a live component;
/// `mem` must be null or a memory manager that outlives the component
unsafe extern "system" fn set_mem_manager<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    mem: *const MemoryManager,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        // SAFETY: the platform keeps the memory manager alive for as long
        // as the component exists
        let Some(mem) = (unsafe { mem.as_ref() }) else {
            return false;
        };
        component.memory_manager_ptr = Some(mem);
        true
    })
}

/// # Safety
/// `this` must be null or the `IInitDoneBase` pointer of a live component
unsafe extern "system" fn get_info<T: AddInWrapper + 'static>(
    this: *mut This<T>,
) -> c_long {
    catch_ffi(0, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return 0;
        };
        c_long::from(component.addin.get_info())
    })
}

/// # Safety
/// `this` must be null or the `IInitDoneBase` pointer of a live component
unsafe extern "system" fn done<T: AddInWrapper + 'static>(this: *mut This<T>) {
    catch_ffi((), || {
        // SAFETY: guaranteed by the caller
        if let Some(component) = unsafe { This::get_component(this) } {
            component.addin.done();
        }
    });
}

impl<T: AddInWrapper + 'static> InitDoneBaseVTable<T> {
    /// The vtable shared by all components with add-in `T`
    pub(super) const VTABLE: Self = Self {
        dtor: 0,
        #[cfg(target_family = "unix")]
        dtor2: 0,
        init,
        set_mem_manager,
        get_info,
        done,
    };
}

impl<T: AddInWrapper + 'static> Default for InitDoneBaseVTable<T> {
    fn default() -> Self {
        Self::VTABLE
    }
}
