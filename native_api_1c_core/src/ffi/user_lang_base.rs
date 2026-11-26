use crate::interface::AddInWrapper;

use super::{panic::catch_ffi, string_utils::get_str};

type This<T> = super::This<{ super::offset::USER_LANG }, T>;

#[repr(C)]
pub struct UserLanguageBaseVTable<T: AddInWrapper + 'static> {
    pub(super) dtor: usize,
    #[cfg(target_family = "unix")]
    pub(super) dtor2: usize,
    pub(super) set_user_interface_language_code:
        unsafe extern "system" fn(*mut This<T>, *const u16),
}

impl<T: AddInWrapper + 'static> UserLanguageBaseVTable<T> {
    /// The vtable shared by all components with add-in `T`
    pub(super) const VTABLE: Self = Self {
        dtor: 0,
        #[cfg(target_family = "unix")]
        dtor2: 0,
        set_user_interface_language_code,
    };
}

impl<T: AddInWrapper + 'static> Default for UserLanguageBaseVTable<T> {
    fn default() -> Self {
        Self::VTABLE
    }
}

/// # Safety
/// `this` must be null or the `UserLanguageBase` pointer of a live component;
/// `lang` must be null or a null-terminated UTF-16 string
unsafe extern "system" fn set_user_interface_language_code<
    T: AddInWrapper + 'static,
>(
    this: *mut This<T>,
    lang: *const u16,
) {
    catch_ffi((), || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return;
        };
        // SAFETY: `lang` is null or a null-terminated string
        let lang = unsafe { get_str(lang) };
        component.addin.set_user_interface_language_code(lang);
    });
}
