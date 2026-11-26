use super::{
    get_str, memory_manager::MemoryManager, offset, panic::catch_ffi,
    provided_types::TVariant,
};
use crate::interface::{AddInWrapper, ParamValue, ParamValues};
use std::{
    ffi::c_long,
    ptr::{self, NonNull},
    slice::from_raw_parts_mut,
};

type This<T> = super::This<{ offset::LANG_EXTENDER }, T>;

#[repr(C)]
pub struct LanguageExtenderBaseVTable<T: AddInWrapper + 'static> {
    pub(super) dtor: usize,
    #[cfg(target_family = "unix")]
    pub(super) dtor2: usize,
    pub(super) register_extension_as:
        unsafe extern "system" fn(*mut This<T>, *mut *mut u16) -> bool,
    pub(super) get_n_props: unsafe extern "system" fn(*mut This<T>) -> c_long,
    pub(super) find_prop:
        unsafe extern "system" fn(*mut This<T>, *const u16) -> c_long,
    pub(super) get_prop_name:
        unsafe extern "system" fn(*mut This<T>, c_long, c_long) -> *const u16,
    pub(super) get_prop_val:
        unsafe extern "system" fn(*mut This<T>, c_long, *mut TVariant) -> bool,
    pub(super) set_prop_val: unsafe extern "system" fn(
        *mut This<T>,
        c_long,
        *const TVariant,
    ) -> bool,
    pub(super) is_prop_readable:
        unsafe extern "system" fn(*mut This<T>, c_long) -> bool,
    pub(super) is_prop_writable:
        unsafe extern "system" fn(*mut This<T>, c_long) -> bool,
    pub(super) get_n_methods: unsafe extern "system" fn(*mut This<T>) -> c_long,
    pub(super) find_method:
        unsafe extern "system" fn(*mut This<T>, *const u16) -> c_long,
    pub(super) get_method_name:
        unsafe extern "system" fn(*mut This<T>, c_long, c_long) -> *const u16,
    pub(super) get_n_params:
        unsafe extern "system" fn(*mut This<T>, c_long) -> c_long,
    pub(super) get_param_def_value: unsafe extern "system" fn(
        *mut This<T>,
        c_long,
        c_long,
        *mut TVariant,
    ) -> bool,
    pub(super) has_ret_val:
        unsafe extern "system" fn(*mut This<T>, c_long) -> bool,
    pub(super) call_as_proc: unsafe extern "system" fn(
        *mut This<T>,
        c_long,
        *mut TVariant,
        c_long,
    ) -> bool,
    pub(super) call_as_func: unsafe extern "system" fn(
        *mut This<T>,
        c_long,
        *mut TVariant,
        *mut TVariant,
        c_long,
    ) -> bool,
}

/// Copies `s` into a string buffer owned by the platform
fn alloc_wstr(mem: &MemoryManager, s: &[u16]) -> Option<NonNull<u16>> {
    let buffer = mem.alloc_str(s.len()).ok()?;
    // SAFETY: `buffer` is a fresh block with room for `s.len()` units, so it
    // cannot overlap `s`
    unsafe { ptr::copy_nonoverlapping(s.as_ptr(), buffer.as_ptr(), s.len()) };
    Some(buffer)
}

/// Index of an add-in item converted to the trait's `usize`, rejecting
/// negative values
fn index(value: c_long) -> Option<usize> {
    usize::try_from(value).ok()
}

/// Parameters of a `CallAsProc` / `CallAsFunc` call; `None` for a negative
/// size or a null array of a non-zero size
/// # Safety
/// A non-null `params` must point to `size_array` initialised variants that
/// nothing else accesses during `'a`
unsafe fn params_slice<'a>(
    params: *mut TVariant,
    size_array: c_long,
) -> Option<&'a mut [TVariant]> {
    let len = index(size_array)?;
    if len == 0 {
        return Some(&mut []);
    }
    if params.is_null() {
        return None;
    }
    // SAFETY: guaranteed by the caller
    Some(unsafe { from_raw_parts_mut(params, len) })
}

/// Writes back only the parameters the add-in changed, so the platform
/// buffers of the rest are neither copied nor released. Stops at the first
/// update that fails and returns `false`: changed parameters before it are
/// already overwritten, while it and the ones after it keep their values
fn write_changed_params(
    mem: &MemoryManager,
    raw: &mut [TVariant],
    before: &[ParamValue],
    after: &ParamValues,
) -> bool {
    raw.iter_mut()
        .zip(before)
        .zip(after.iter())
        .filter(|((_, old), new)| old != new)
        .all(|((variant, _), new)| variant.update_from_return(mem, new).is_ok())
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `name` must be null or writable
unsafe extern "system" fn register_extension_as<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    name: *mut *mut u16,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(allocator) = component.memory_manager_ptr else {
            return false;
        };
        if name.is_null() {
            return false;
        }
        let extension_name = component.addin.register_extension_as();
        let Some(buffer) = alloc_wstr(allocator, extension_name) else {
            return false;
        };
        // SAFETY: `name` is non-null and writable
        unsafe { name.write(buffer.as_ptr()) };
        true
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn get_n_props<T: AddInWrapper + 'static>(
    this: *mut This<T>,
) -> c_long {
    catch_ffi(0, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return 0;
        };
        c_long::try_from(component.addin.get_n_props()).unwrap_or(0)
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `name` must be null or a null-terminated UTF-16 string
unsafe extern "system" fn find_prop<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    name: *const u16,
) -> c_long {
    catch_ffi(-1, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return -1;
        };
        // SAFETY: `name` is null or a null-terminated string
        let name = unsafe { get_str(name) };
        component
            .addin
            .find_prop(name)
            .and_then(|i| c_long::try_from(i).ok())
            .unwrap_or(-1)
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn get_prop_name<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
    alias: c_long,
) -> *const u16 {
    catch_ffi(ptr::null(), || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return ptr::null();
        };
        let Some(allocator) = component.memory_manager_ptr else {
            return ptr::null();
        };
        let (Some(num), Some(alias)) = (index(num), index(alias)) else {
            return ptr::null();
        };
        let Some(prop_name) = component.addin.get_prop_name(num, alias) else {
            return ptr::null();
        };
        alloc_wstr(allocator, &prop_name)
            .map_or(ptr::null(), |buffer| buffer.as_ptr().cast_const())
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `val` must be null or a variant owned by the platform
unsafe extern "system" fn get_prop_val<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
    val: *mut TVariant,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(mem_mngr) = component.memory_manager_ptr else {
            return false;
        };
        let Some(num) = index(num) else {
            return false;
        };
        // SAFETY: `val` is null or a variant nothing else accesses now
        let Some(val) = (unsafe { val.as_mut() }) else {
            return false;
        };
        match component.addin.get_prop_val(num) {
            Ok(prop_val) => val.update_from_return(mem_mngr, &prop_val).is_ok(),
            Err(()) => false,
        }
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `val` must be null or a valid variant
unsafe extern "system" fn set_prop_val<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
    val: *const TVariant,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(num) = index(num) else {
            return false;
        };
        // SAFETY: `val` is null or a valid variant
        let Some(val) = (unsafe { val.as_ref() }) else {
            return false;
        };
        component.addin.set_prop_val(num, val.into()).is_ok()
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn is_prop_readable<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        index(num).is_some_and(|num| component.addin.is_prop_readable(num))
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn is_prop_writable<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        index(num).is_some_and(|num| component.addin.is_prop_writable(num))
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn get_n_methods<T: AddInWrapper + 'static>(
    this: *mut This<T>,
) -> c_long {
    catch_ffi(0, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return 0;
        };
        c_long::try_from(component.addin.get_n_methods()).unwrap_or(0)
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `name` must be null or a null-terminated UTF-16 string
unsafe extern "system" fn find_method<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    name: *const u16,
) -> c_long {
    catch_ffi(-1, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return -1;
        };
        // SAFETY: `name` is null or a null-terminated string
        let name = unsafe { get_str(name) };
        component
            .addin
            .find_method(name)
            .and_then(|i| c_long::try_from(i).ok())
            .unwrap_or(-1)
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn get_method_name<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
    alias: c_long,
) -> *const u16 {
    catch_ffi(ptr::null(), || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return ptr::null();
        };
        let Some(allocator) = component.memory_manager_ptr else {
            return ptr::null();
        };
        let (Some(num), Some(alias)) = (index(num), index(alias)) else {
            return ptr::null();
        };
        let Some(method_name) = component.addin.get_method_name(num, alias)
        else {
            return ptr::null();
        };
        alloc_wstr(allocator, &method_name)
            .map_or(ptr::null(), |buffer| buffer.as_ptr().cast_const())
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn get_n_params<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    num: c_long,
) -> c_long {
    catch_ffi(0, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return 0;
        };
        index(num)
            .map(|num| component.addin.get_n_params(num))
            .and_then(|n| c_long::try_from(n).ok())
            .unwrap_or(0)
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `val` must be null or a variant owned by the platform
unsafe extern "system" fn get_param_def_value<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    method_num: c_long,
    param_num: c_long,
    val: *mut TVariant,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(mem) = component.memory_manager_ptr else {
            return false;
        };
        let (Some(method_num), Some(param_num)) =
            (index(method_num), index(param_num))
        else {
            return false;
        };
        // SAFETY: `val` is null or a variant nothing else accesses now
        let Some(val) = (unsafe { val.as_mut() }) else {
            return false;
        };
        match component.addin.get_param_def_value(method_num, param_num) {
            Some(def_value) => val.update_from_return(mem, &def_value).is_ok(),
            None => false,
        }
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component
unsafe extern "system" fn has_ret_val<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    method_num: c_long,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        index(method_num)
            .is_some_and(|method_num| component.addin.has_ret_val(method_num))
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; a non-null `params` must point to `size_array` variants owned
/// by the platform
unsafe extern "system" fn call_as_proc<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    method_num: c_long,
    params: *mut TVariant,
    size_array: c_long,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(mem_mngr) = component.memory_manager_ptr else {
            return false;
        };
        let Some(method_num) = index(method_num) else {
            return false;
        };
        // SAFETY: `params` points to `size_array` variants if non-null
        let Some(parameters_raw) =
            (unsafe { params_slice(params, size_array) })
        else {
            return false;
        };
        let before: Vec<ParamValue> =
            parameters_raw.iter().map(ParamValue::from).collect();
        let mut parameters_values = ParamValues::new(before.clone());

        if component
            .addin
            .call_as_proc(method_num, &mut parameters_values)
            .is_err()
        {
            return false;
        }

        write_changed_params(
            mem_mngr,
            parameters_raw,
            &before,
            &parameters_values,
        )
    })
}

/// # Safety
/// `this` must be null or the `ILanguageExtenderBase` pointer of a live
/// component; `ret_value` must be null or a variant owned by the platform; a
/// non-null `params` must point to `size_array` variants owned by the platform
unsafe extern "system" fn call_as_func<T: AddInWrapper + 'static>(
    this: *mut This<T>,
    method_num: c_long,
    ret_value: *mut TVariant,
    params: *mut TVariant,
    size_array: c_long,
) -> bool {
    catch_ffi(false, || {
        // SAFETY: guaranteed by the caller
        let Some(component) = (unsafe { This::get_component(this) }) else {
            return false;
        };
        let Some(mem_mngr) = component.memory_manager_ptr else {
            return false;
        };
        let Some(method_num) = index(method_num) else {
            return false;
        };
        if ret_value.is_null() {
            return false;
        }
        // SAFETY: `params` points to `size_array` variants if non-null
        let Some(parameters_raw) =
            (unsafe { params_slice(params, size_array) })
        else {
            return false;
        };
        let before: Vec<ParamValue> =
            parameters_raw.iter().map(ParamValue::from).collect();
        let mut parameters_values = ParamValues::new(before.clone());

        let Ok(ret_val) = component
            .addin
            .call_as_func(method_num, &mut parameters_values)
        else {
            return false;
        };

        // parameters first: on a failed allocation nothing is left in
        // `ret_value` that the platform would not free after `false`
        if !write_changed_params(
            mem_mngr,
            parameters_raw,
            &before,
            &parameters_values,
        ) {
            return false;
        }

        // SAFETY: `ret_value` is non-null and nothing else accesses it now
        let ret_value = unsafe { &mut *ret_value };
        ret_value.update_from_return(mem_mngr, &ret_val).is_ok()
    })
}

impl<T: AddInWrapper + 'static> LanguageExtenderBaseVTable<T> {
    /// The vtable shared by all components with add-in `T`
    pub(super) const VTABLE: Self = Self {
        dtor: 0,
        #[cfg(target_family = "unix")]
        dtor2: 0,
        register_extension_as,
        get_n_props,
        find_prop,
        get_prop_name,
        get_prop_val,
        set_prop_val,
        is_prop_readable,
        is_prop_writable,
        get_n_methods,
        find_method,
        get_method_name,
        get_n_params,
        get_param_def_value,
        has_ret_val,
        call_as_proc,
        call_as_func,
    };
}

impl<T: AddInWrapper + 'static> Default for LanguageExtenderBaseVTable<T> {
    fn default() -> Self {
        Self::VTABLE
    }
}
