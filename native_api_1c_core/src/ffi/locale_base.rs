use crate::interface::AddInWrapper;

use super::{panic::catch_ffi, string_utils::get_str};

type This<T> = super::This<{ super::offset::LOCALE }, T>;

#[repr(C)]
pub struct LocaleBaseVTable<T: AddInWrapper + 'static> {
    pub(super) dtor: usize,
    #[cfg(target_family = "unix")]
    pub(super) dtor2: usize,
    pub(super) set_locale: unsafe extern "system" fn(*mut This<T>, *const u16),
}

impl<T: AddInWrapper + 'static> LocaleBaseVTable<T> {
    /// The vtable shared by all components with add-in `T`
    pub(super) const VTABLE: Self = Self {
        dtor: 0,
        #[cfg(target_family = "unix")]
        dtor2: 0,
        set_locale,
    };
}

impl<T: AddInWrapper + 'static> Default for LocaleBaseVTable<T> {
    fn default() -> Self {
        Self::VTABLE
    }
}

/// # Safety
/// `this` must be null or the `LocaleBase` pointer of a live component; `loc`
/// must be null or a null-terminated UTF-16 string
unsafe extern "system" fn set_locale<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    loc: *const u16,
) {
    catch_ffi((), || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return;
        };
        // SAFETY: `loc` is null or a null-terminated string
        let loc = unsafe { get_str(loc) };
        component.addin.set_locale(loc);
    });
}
