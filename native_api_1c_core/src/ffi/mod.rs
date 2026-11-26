//!
//! FFI bindings for 1C:Enterprise Native API are divided between several
//! submodules according to what C++ class they originate from
//!
use std::{
    ffi::{c_long, c_void},
    mem::offset_of,
    ptr,
};

use crate::interface::AddInWrapper;

use self::{
    connection::Connection, init_done::InitDoneBaseVTable,
    lang_extender::LanguageExtenderBaseVTable, locale_base::LocaleBaseVTable,
    memory_manager::MemoryManager, panic::catch_ffi, string_utils::get_str,
    user_lang_base::UserLanguageBaseVTable,
};

/// Implementation of `Connection` - replacement for `IAddInDefBase`
pub mod connection;
/// Implementation of `InitDone` - replacement for `IInitDoneBase`
pub mod init_done;
/// Implementation of `LanguageExtender` - replacement for `ILanguageExtenderBase`
pub mod lang_extender;
/// Implementation of `LocaleBase`
pub mod locale_base;
/// Implementation of `MemoryManager` - replacement for `IMemoryManager`
pub mod memory_manager;
/// Containment of panics at FFI boundaries
mod panic;
/// Implementations of types, provided by Native API for easy of use in Rust
pub mod provided_types;
/// Functions to convert between Rust and 1C strings
pub mod string_utils;
/// Mock 1C platform objects for unit tests
#[cfg(test)]
pub(crate) mod test_harness;
/// Implementation of `UserLanguageBase`
pub mod user_lang_base;

/// Scheme of attaching to 1C platform process
#[repr(C)]
#[derive(Debug)]
#[allow(dead_code)]
pub enum AttachType {
    /// Attach to 1C platform process
    NotIsolated = 1,
    /// Attach to separate process
    Isolated,
    /// Any of the above
    Any,
}

/// Struct to extract pointer to `Component` from it's interface components
/// In some places we need to get pointer to `Component` from it's interface
/// components, so we need to calculate offset of `Component` in memory
#[repr(C)]
struct This<const OFFSET: usize, T: AddInWrapper + 'static> {
    ptr: *mut Component<T>,
}

mod offset {
    pub const INIT_DONE: usize = 0;
    pub const LANG_EXTENDER: usize = 1;
    pub const LOCALE: usize = 2;
    pub const USER_LANG: usize = 3;
}

impl<const OFFSET: usize, T: AddInWrapper + 'static> This<OFFSET, T> {
    /// Recovers the component from the pointer to its interface `OFFSET`
    /// # Safety
    /// `this` must be null or point to the vtable slot `OFFSET` of a live
    /// `Component<T>` made by `create_component`, with provenance over the
    /// whole component, and nothing else may access the component during `'a`.
    /// The platform calls the component's interfaces one at a time: while the
    /// returned `&mut` is alive, it must not re-enter any interface method on
    /// the same component, neither from another thread nor from a callback
    /// the add-in makes during the call.
    unsafe fn get_component<'a>(
        this: *mut Self,
    ) -> Option<&'a mut Component<T>> {
        if this.is_null() {
            return None;
        }
        // SAFETY: slot `OFFSET` lies `OFFSET` pointers past the start of the
        // component, inside the same allocation
        let component = unsafe { this.byte_sub(OFFSET * size_of::<usize>()) };
        // SAFETY: the pointer is non-null, aligned and points to a live
        // component that is not otherwise accessed during `'a`
        Some(unsafe { &mut *component.cast::<Component<T>>() })
    }
}

#[repr(C)]
struct Component<T: AddInWrapper + 'static> {
    // 1C Interface
    init_done_ptr: &'static InitDoneBaseVTable<T>,
    lang_extender_ptr: &'static LanguageExtenderBaseVTable<T>,
    locale_ptr: &'static LocaleBaseVTable<T>,
    usr_lang_ptr: &'static UserLanguageBaseVTable<T>,

    // read by `destroy_component` through `ComponentWrapper`, must stay right
    // after the vtable pointers
    destroy: unsafe extern "system" fn(*mut *mut Component<T>),

    // storage for additional interfaces
    memory_manager_ptr: Option<&'static MemoryManager>,
    connection_ptr: Option<&'static Connection>,
    locale: Option<String>,
    user_interface_language_code: Option<String>,

    // rust part
    addin: T,
}

/// Prefix of every `Component<T>`, the part `destroy_component` can read
/// without knowing `T`
#[repr(C)]
struct ComponentWrapper {
    vptr1: usize,
    vptr2: usize,
    vptr3: usize,
    vptr4: usize,
    destroy: unsafe extern "system" fn(*mut *mut c_void),
}

/// # Safety
/// `component` must be null or point to a pointer that is null or comes from
/// `create_component::<T>` and is not used afterwards
unsafe extern "system" fn destroy<T: AddInWrapper + 'static>(
    component: *mut *mut Component<T>,
) {
    catch_ffi((), || {
        if component.is_null() {
            return;
        }
        // SAFETY: a non-null `component` is readable per the contract
        let component = unsafe { component.read() };
        if component.is_null() {
            return;
        }
        // SAFETY: the pointer comes from `Box::into_raw` in
        // `create_component::<T>` and is released only here, once; if the
        // add-in's `Drop` panics, unwinding still frees the box
        drop(unsafe { Box::from_raw(component) });
    });
}

/// # Safety
/// `component` must be null or a valid pointer to a `Component` from
/// GetClassObject call
pub unsafe fn create_component<T: AddInWrapper + 'static>(
    component: *mut *mut c_void,
    addin: T,
) -> c_long {
    const {
        assert!(
            offset_of!(Component<T>, destroy)
                == offset_of!(ComponentWrapper, destroy)
        );
    }

    catch_ffi(0, || {
        if component.is_null() {
            return 0;
        }
        let c = Box::new(Component {
            init_done_ptr: &InitDoneBaseVTable::VTABLE,
            lang_extender_ptr: &LanguageExtenderBaseVTable::VTABLE,
            locale_ptr: &LocaleBaseVTable::VTABLE,
            usr_lang_ptr: &UserLanguageBaseVTable::VTABLE,

            destroy: destroy::<T>,
            memory_manager_ptr: None,
            connection_ptr: None,
            locale: None,
            user_interface_language_code: None,
            addin,
        });

        // SAFETY: a non-null `component` is writable per the contract
        unsafe { component.write(Box::into_raw(c).cast()) };
        1
    })
}

/// # Safety
/// `component` must be null or a valid pointer to a pointer that is null or
/// comes from `create_component`, from DestroyObject call
pub unsafe fn destroy_component(component: *mut *mut c_void) -> c_long {
    catch_ffi(0, || {
        if component.is_null() {
            return 0;
        }
        // cleared before the add-in is dropped, so a panicking `Drop` cannot
        // leave the platform with a dangling pointer
        // SAFETY: a non-null `component` is readable and writable per the
        // contract
        let mut object = unsafe { component.replace(ptr::null_mut()) };
        if object.is_null() {
            return 0;
        }
        // SAFETY: `object` comes from `create_component`, and `Component<T>`
        // starts with the fields of `ComponentWrapper` (checked there)
        let destroy = unsafe { (*object.cast::<ComponentWrapper>()).destroy };
        // SAFETY: `destroy` is `destroy::<T>` of this very component, which
        // takes a pointer to the component pointer; the component is no
        // longer reachable through `*component`
        unsafe { destroy(&mut object) };
        0
    })
}

#[cfg(test)]
mod tests {
    use std::{mem::offset_of, ptr};

    use super::{
        Component, ComponentWrapper, destroy_component,
        provided_types::{TVariant, VariantType},
        string_utils::{os_string, os_string_nil},
        test_harness::{
            DropPanickingAddIn, MockConnection, MockMemoryManager,
            PanickingAddIn, RawComponent, TestAddIn, blob_variant,
            free_variant, free_wstr, wstr_variant,
        },
    };
    use crate::interface::{AddInWrapper, ParamValue};

    /// Component with the memory manager set, as after `SetMemManager`
    fn component_with_memory<T: AddInWrapper + 'static>(
        addin: T,
        memory: &MockMemoryManager,
    ) -> RawComponent<T> {
        let component = RawComponent::new(addin);
        let (this, init_done) = component.init_done();
        // SAFETY: `this` is an interface pointer of the live component
        let set = unsafe {
            (init_done.set_mem_manager)(this, ptr::from_ref(memory.manager()))
        };
        assert!(set);
        component
    }

    #[test]
    fn test_component_destroy_offset_matches_wrapper() {
        assert_eq!(
            offset_of!(Component<TestAddIn>, destroy),
            4 * size_of::<usize>()
        );
        assert_eq!(
            offset_of!(ComponentWrapper, destroy),
            4 * size_of::<usize>()
        );
    }

    #[test]
    fn test_full_lifecycle_via_vtables() {
        let memory = MockMemoryManager::new();
        let connection = MockConnection::new();
        let mut component = RawComponent::new(TestAddIn::new());
        let (init_this, init_done) = component.init_done();
        let (this, lang) = component.lang_extender();
        let (locale_this, locale) = component.locale();
        let (user_lang_this, user_lang) = component.user_lang();
        let prop = os_string_nil("Value");
        let swap = os_string_nil("Swap");
        let loc = os_string_nil("ru_RU");
        let lang_code = os_string_nil("ru");

        // SAFETY: every call passes interface pointers of the live component
        // and valid arguments, as the platform does
        unsafe {
            let mem = ptr::from_ref(memory.manager());
            assert!((init_done.set_mem_manager)(init_this, mem));
            let conn = ptr::from_ref(connection.connection());
            assert!((init_done.init)(init_this, conn));
            assert_eq!((init_done.get_info)(init_this), 2000);

            let mut name = ptr::null_mut();
            assert!((lang.register_extension_as)(this, &mut name));
            assert_eq!(free_wstr(&memory, name), "TestAddIn");

            (locale.set_locale)(locale_this, loc.as_ptr());
            (user_lang.set_user_interface_language_code)(
                user_lang_this,
                lang_code.as_ptr(),
            );

            assert_eq!((lang.get_n_props)(this), 1);
            assert_eq!((lang.find_prop)(this, prop.as_ptr()), 0);
            let prop_name = (lang.get_prop_name)(this, 0, 1);
            assert_eq!(free_wstr(&memory, prop_name), "Value");
            assert!((lang.is_prop_readable)(this, 0));
            assert!((lang.is_prop_writable)(this, 0));

            let mut val = TVariant::default();
            assert!((lang.get_prop_val)(this, 0, &mut val));
            let hello = ParamValue::String(os_string("hello"));
            assert_eq!(ParamValue::from(&val), hello);
            free_variant(&memory, &mut val);
            val.update_to_i32(5);
            assert!((lang.set_prop_val)(this, 0, &val));

            assert_eq!((lang.get_n_methods)(this), 2);
            assert_eq!((lang.find_method)(this, swap.as_ptr()), 1);
            let method_name = (lang.get_method_name)(this, 1, 0);
            assert_eq!(free_wstr(&memory, method_name), "Swap");
            assert_eq!((lang.get_n_params)(this, 1), 1);
            let mut def = TVariant::default();
            assert!((lang.get_param_def_value)(this, 1, 0, &mut def));
            assert_eq!(ParamValue::from(&def), ParamValue::I32(7));
            assert!((lang.has_ret_val)(this, 1));

            let out = ParamValue::String(os_string("out"));
            let mut params = [wstr_variant(&memory, "in")];
            assert!((lang.call_as_proc)(this, 1, params.as_mut_ptr(), 1));
            assert_eq!(ParamValue::from(&params[0]), out);
            let mut ret = TVariant::default();
            let called =
                (lang.call_as_func)(this, 1, &mut ret, params.as_mut_ptr(), 1);
            assert!(called);
            assert_eq!(ParamValue::from(&params[0]), out);
            assert_eq!(
                ParamValue::from(&ret),
                ParamValue::String(os_string("ret"))
            );
            free_variant(&memory, &mut params[0]);
            free_variant(&memory, &mut ret);

            (init_done.done)(init_this);
        }

        let addin = component.addin();
        assert_eq!(addin.value, ParamValue::I32(5));
        assert!(addin.done);
        assert!(
            addin
                .connection
                .is_some_and(|conn| { ptr::eq(conn, connection.connection()) })
        );
        assert_eq!(addin.locale, loc);
        assert_eq!(addin.language, lang_code);

        assert_eq!(component.destroy(), 0);
        assert!(component.ptr.is_null());
        assert_eq!(memory.live_allocations(), 0);
        assert_eq!(memory.alloc_count(), memory.free_count());
    }

    #[test]
    fn test_destroy_component_null_and_double_destroy() {
        // SAFETY: null pointers are part of the contract
        unsafe {
            assert_eq!(destroy_component(ptr::null_mut()), 0);
            let mut null = ptr::null_mut();
            assert_eq!(destroy_component(&mut null), 0);
            assert!(null.is_null());
        }

        let mut component = RawComponent::new(TestAddIn::new());
        assert_eq!(component.destroy(), 0);
        assert!(component.ptr.is_null());
        assert_eq!(component.destroy(), 0);
        assert!(component.ptr.is_null());
    }

    #[test]
    fn test_panicking_addin_caught_on_every_vtable_method() {
        let memory = MockMemoryManager::new();
        let connection = MockConnection::new();
        let component = component_with_memory(PanickingAddIn, &memory);
        let (init_this, init_done) = component.init_done();
        let (this, lang) = component.lang_extender();
        let (locale_this, locale) = component.locale();
        let (user_lang_this, user_lang) = component.user_lang();
        let name = os_string_nil("Value");

        // SAFETY: every call passes interface pointers of the live component
        // and valid arguments; the add-in panics in each of them
        unsafe {
            let conn = ptr::from_ref(connection.connection());
            assert!(!(init_done.init)(init_this, conn));
            assert_eq!((init_done.get_info)(init_this), 0);
            (init_done.done)(init_this);

            let mut out = ptr::null_mut();
            assert!(!(lang.register_extension_as)(this, &mut out));
            assert!(out.is_null());
            assert_eq!((lang.get_n_props)(this), 0);
            assert_eq!((lang.find_prop)(this, name.as_ptr()), -1);
            assert!((lang.get_prop_name)(this, 0, 0).is_null());
            let mut val = TVariant::default();
            assert!(!(lang.get_prop_val)(this, 0, &mut val));
            assert!(!(lang.set_prop_val)(this, 0, &val));
            assert!(!(lang.is_prop_readable)(this, 0));
            assert!(!(lang.is_prop_writable)(this, 0));
            assert_eq!((lang.get_n_methods)(this), 0);
            assert_eq!((lang.find_method)(this, name.as_ptr()), -1);
            assert!((lang.get_method_name)(this, 0, 0).is_null());
            assert_eq!((lang.get_n_params)(this, 0), 0);
            assert!(!(lang.get_param_def_value)(this, 0, 0, &mut val));
            assert!(!(lang.has_ret_val)(this, 0));
            let mut params = [TVariant::default()];
            assert!(!(lang.call_as_proc)(this, 0, params.as_mut_ptr(), 1));
            let called =
                (lang.call_as_func)(this, 0, &mut val, params.as_mut_ptr(), 1);
            assert!(!called);
            assert_eq!(val.variant_type(), Some(VariantType::Empty));

            (locale.set_locale)(locale_this, name.as_ptr());
            (user_lang.set_user_interface_language_code)(
                user_lang_this,
                name.as_ptr(),
            );
        }
        assert_eq!(memory.live_allocations(), 0);
    }

    #[test]
    fn test_panicking_drop_caught_in_destroy_component() {
        let mut component = RawComponent::new(DropPanickingAddIn {
            payload: vec![1, 2, 3],
        });
        assert_eq!(component.addin().payload, [1, 2, 3]);
        assert_eq!(component.destroy(), 0);
        assert!(component.ptr.is_null());
        assert_eq!(component.destroy(), 0);
    }

    #[test]
    fn test_null_pointers_and_negative_indices_safe() {
        let memory = MockMemoryManager::new();
        let connection = MockConnection::new();
        let component = component_with_memory(TestAddIn::new(), &memory);
        let (init_this, init_done) = component.init_done();
        let (this, lang) = component.lang_extender();
        let (locale_this, locale) = component.locale();
        let (user_lang_this, user_lang) = component.user_lang();
        let text = os_string_nil("ru");
        let mem = ptr::from_ref(memory.manager());
        let conn = ptr::from_ref(connection.connection());
        let mut val = TVariant::default();
        let mut ret = TVariant::default();

        // SAFETY: the pointers are null or valid; the component is live
        unsafe {
            // null `this`
            assert!(!(init_done.init)(ptr::null_mut(), conn));
            assert!(!(init_done.set_mem_manager)(ptr::null_mut(), mem));
            assert_eq!((init_done.get_info)(ptr::null_mut()), 0);
            (init_done.done)(ptr::null_mut());
            (locale.set_locale)(ptr::null_mut(), text.as_ptr());
            (user_lang.set_user_interface_language_code)(
                ptr::null_mut(),
                text.as_ptr(),
            );
            assert_eq!((lang.get_n_props)(ptr::null_mut()), 0);
            assert_eq!((lang.find_prop)(ptr::null_mut(), text.as_ptr()), -1);
            assert!((lang.get_prop_name)(ptr::null_mut(), 0, 0).is_null());
            assert!(!(lang.get_prop_val)(ptr::null_mut(), 0, &mut val));
            assert_eq!((lang.get_n_methods)(ptr::null_mut()), 0);
            let null_this = ptr::null_mut();
            assert!(!(lang.call_as_proc)(null_this, 0, ptr::null_mut(), 0));
            let called =
                (lang.call_as_func)(null_this, 0, &mut ret, ptr::null_mut(), 0);
            assert!(!called);

            // null arguments
            assert!(!(init_done.init)(init_this, ptr::null()));
            assert!(!(init_done.set_mem_manager)(init_this, ptr::null()));
            assert!(!(lang.register_extension_as)(this, ptr::null_mut()));
            assert_eq!((lang.find_prop)(this, ptr::null()), -1);
            assert_eq!((lang.find_method)(this, ptr::null()), -1);
            assert!(!(lang.get_prop_val)(this, 0, ptr::null_mut()));
            assert!(!(lang.set_prop_val)(this, 0, ptr::null()));
            let def = (lang.get_param_def_value)(this, 1, 0, ptr::null_mut());
            assert!(!def);
            assert!((lang.call_as_proc)(this, 0, ptr::null_mut(), 0));
            assert!(!(lang.call_as_proc)(this, 1, ptr::null_mut(), 1));
            assert!((lang.call_as_func)(this, 0, &mut ret, ptr::null_mut(), 0));
            assert_eq!(ParamValue::from(&ret), ParamValue::I32(0));
            let called =
                (lang.call_as_func)(this, 1, &mut ret, ptr::null_mut(), 1);
            assert!(!called);
            let null_ret = ptr::null_mut();
            let called =
                (lang.call_as_func)(this, 0, null_ret, ptr::null_mut(), 0);
            assert!(!called);
            (locale.set_locale)(locale_this, ptr::null());
            (user_lang.set_user_interface_language_code)(
                user_lang_this,
                ptr::null(),
            );

            // negative indices and sizes
            assert!((lang.get_prop_name)(this, -1, 0).is_null());
            assert!((lang.get_prop_name)(this, 0, -1).is_null());
            assert!(!(lang.get_prop_val)(this, -1, &mut val));
            assert!(!(lang.set_prop_val)(this, -1, &val));
            assert!(!(lang.is_prop_readable)(this, -1));
            assert!(!(lang.is_prop_writable)(this, -1));
            assert!((lang.get_method_name)(this, -1, 0).is_null());
            assert!((lang.get_method_name)(this, 0, -1).is_null());
            assert_eq!((lang.get_n_params)(this, -1), 0);
            assert!(!(lang.get_param_def_value)(this, -1, 0, &mut val));
            assert!(!(lang.get_param_def_value)(this, 1, -1, &mut val));
            assert!(!(lang.has_ret_val)(this, -1));
            assert!(!(lang.call_as_proc)(this, -1, ptr::null_mut(), 0));
            assert!(!(lang.call_as_proc)(this, 0, ptr::null_mut(), -1));
            let called =
                (lang.call_as_func)(this, -1, &mut ret, ptr::null_mut(), 0);
            assert!(!called);
            let called =
                (lang.call_as_func)(this, 0, &mut ret, ptr::null_mut(), -1);
            assert!(!called);
        }

        let addin = component.addin();
        // a negative index must be rejected before it reaches the add-in
        assert_eq!(addin.negative_indices.get(), 0);
        assert!(addin.connection.is_none());
        assert!(addin.locale.is_empty());
        assert!(addin.language.is_empty());
        assert_eq!(val.variant_type(), Some(VariantType::Empty));
        assert_eq!(memory.live_allocations(), 0);
    }

    #[test]
    fn test_unchanged_in_params_not_reallocated() {
        let memory = MockMemoryManager::new();
        let component = component_with_memory(TestAddIn::new(), &memory);
        let (this, lang) = component.lang_extender();
        let mut params = [
            wstr_variant(&memory, "text"),
            blob_variant(&memory, &[1, 2, 3]),
        ];
        // SAFETY: the variants were just made as a string and a blob
        let buffers = unsafe {
            (params[0].value.data_str.ptr, params[1].value.data_blob.ptr)
        };
        let allocs = memory.alloc_count();
        let frees = memory.free_count();
        let mut ret = TVariant::default();

        // SAFETY: `this` belongs to the live component and `params` holds two
        // platform-owned variants
        let (proc_ok, func_ok) = unsafe {
            (
                (lang.call_as_proc)(this, 0, params.as_mut_ptr(), 2),
                (lang.call_as_func)(this, 0, &mut ret, params.as_mut_ptr(), 2),
            )
        };
        assert!(proc_ok);
        assert!(func_ok);
        assert_eq!(ParamValue::from(&ret), ParamValue::I32(2));
        assert_eq!(memory.alloc_count(), allocs);
        assert_eq!(memory.free_count(), frees);
        // SAFETY: the types did not change, see the counters above
        let after = unsafe {
            (params[0].value.data_str.ptr, params[1].value.data_blob.ptr)
        };
        assert_eq!(after, buffers);
        assert_eq!(
            ParamValue::from(&params[0]),
            ParamValue::String(os_string("text"))
        );
        assert_eq!(
            ParamValue::from(&params[1]),
            ParamValue::Blob(vec![1, 2, 3])
        );

        for param in &mut params {
            free_variant(&memory, param);
        }
        assert_eq!(memory.live_allocations(), 0);
    }

    #[test]
    fn test_oom_in_get_prop_val_and_call_as_func_returns_false() {
        let memory = MockMemoryManager::new();
        let component = component_with_memory(TestAddIn::new(), &memory);
        let (this, lang) = component.lang_extender();
        let mut val = TVariant::default();
        // fails writing the changed parameter
        let mut params = [TVariant::default()];
        // fails writing the return value, the parameter stays unchanged
        let mut unchanged = [wstr_variant(&memory, "out")];
        let mut ret = TVariant::default();

        // SAFETY: `this` belongs to the live component and every variant
        // pointer is valid
        unsafe {
            memory.set_fail_next(true);
            assert!(!(lang.get_prop_val)(this, 0, &mut val));

            memory.set_fail_next(true);
            let called =
                (lang.call_as_func)(this, 1, &mut ret, params.as_mut_ptr(), 1);
            assert!(!called);
            assert_eq!(params[0].variant_type(), Some(VariantType::Empty));

            memory.set_fail_next(true);
            let called = (lang.call_as_func)(
                this,
                1,
                &mut ret,
                unchanged.as_mut_ptr(),
                1,
            );
            assert!(!called);
        }

        assert_eq!(val.variant_type(), Some(VariantType::Empty));
        assert_eq!(ret.variant_type(), Some(VariantType::Empty));
        free_variant(&memory, &mut unchanged[0]);
        assert_eq!(memory.live_allocations(), 0);
    }

    /// Length stored in a string or blob variant that holds a buffer
    fn stored_len(variant: &TVariant) -> Option<u32> {
        let (ptr, len) = match variant.variant_type()? {
            VariantType::WStr => {
                // SAFETY: `vt` marks `data_str` as the active field
                let data = unsafe { variant.value.data_str };
                (data.ptr.cast::<u8>(), data.len)
            }
            VariantType::Blob => {
                // SAFETY: `vt` marks `data_blob` as the active field
                let data = unsafe { variant.value.data_blob };
                (data.ptr, data.len)
            }
            _ => return None,
        };
        (!ptr.is_null()).then_some(len)
    }

    #[test]
    fn test_empty_string_and_blob_reach_the_platform() {
        for empty in
            [ParamValue::String(Vec::new()), ParamValue::Blob(Vec::new())]
        {
            let memory = MockMemoryManager::new();
            let mut addin = TestAddIn::new();
            addin.value = empty.clone();
            addin.reply = Some(empty.clone());
            let component = component_with_memory(addin, &memory);
            let (this, lang) = component.lang_extender();
            let mut val = TVariant::default();
            let mut def = TVariant::default();
            let mut ret = TVariant::default();
            let mut params = [wstr_variant(&memory, "in")];

            // SAFETY: `this` belongs to the live component and every variant
            // pointer is valid
            unsafe {
                assert!((lang.get_prop_val)(this, 0, &mut val));
                assert!((lang.get_param_def_value)(this, 1, 0, &mut def));
                let called = (lang.call_as_func)(
                    this,
                    1,
                    &mut ret,
                    params.as_mut_ptr(),
                    1,
                );
                assert!(called);
            }

            for variant in [&mut val, &mut def, &mut ret, &mut params[0]] {
                assert_eq!(stored_len(variant), Some(0));
                assert_eq!(ParamValue::from(&*variant), empty);
                free_variant(&memory, variant);
            }
            assert_eq!(memory.live_allocations(), 0);
            assert_eq!(memory.alloc_count(), memory.free_count());
        }
    }
}
