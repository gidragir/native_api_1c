mod parse;

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use parse::ExternAddInsDesc;
use syn::LitStr;

static ASCII_LOWER: [char; 50] = [
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', // numbers
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', // ASCII uppercase
    'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', // ASCII uppercase
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', // ASCII lowercase
    'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', // ASCII lowercase
];

pub fn extern_functions(
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let extern_add_ins = syn::parse_macro_input!(input as ExternAddInsDesc);

    if extern_add_ins.components.len() > ASCII_LOWER.len() {
        return quote! {
            compile_error!("Too many components, max is 50");
        }
        .into();
    }

    // mixed-site hygiene keeps these locals out of reach of the user's
    // constructor expressions
    let first = Ident::new("first", Span::mixed_site());
    let second = Ident::new("second", Span::mixed_site());
    let slot = Ident::new("slot", Span::mixed_site());

    let mut create_by_alias = TokenStream::new();
    for (add_in_desc, alias) in
        extern_add_ins.components.iter().zip(ASCII_LOWER)
    {
        // aliases are ASCII, so each is a single UTF-16 unit
        let alias = Literal::u16_suffixed(alias as u16);
        let init_tkn = &add_in_desc.init_tkn;

        create_by_alias.extend(quote! {
            if #first == #alias && #second == 0 {
                let add_in = #init_tkn;
                // SAFETY: `slot` is a `&mut`, so it is valid for writes
                return unsafe {
                    native_api_1c::native_api_1c_core::ffi::create_component(
                        ::std::ptr::from_mut(#slot),
                        add_in,
                    )
                };
            }
        })
    }
    let get_class_object_body = catch_export(
        quote! {
            if name.is_null() || component.is_null() {
                return 0;
            }
            // SAFETY: `name` is non-null, and the caller of `GetClassObject`
            // guarantees it is null-terminated, so its first unit is readable
            let #first = unsafe { *name };
            let #second = if #first == 0 {
                0
            } else {
                // SAFETY: the first unit is not the terminator, so the string
                // goes on and its second unit is readable
                unsafe { *name.add(1) }
            };
            // SAFETY: `component` is non-null, and the caller of
            // `GetClassObject` guarantees that it points to a writable
            // component slot that nothing else accesses during the call
            let #slot = unsafe { &mut *component };
            __native_api_1c_get_class_object(#first, #second, #slot)
        },
        quote! { 0 },
    );

    let get_attach_type_body = catch_export(
        quote! { native_api_1c::native_api_1c_core::ffi::AttachType::Any },
        quote! { native_api_1c::native_api_1c_core::ffi::AttachType::Any },
    );

    let destroy_object_body = catch_export(
        quote! {
            // SAFETY: the contract of `destroy_component` is the one of
            // `DestroyObject`: `component` is null or points to a slot that
            // is null or was filled by `GetClassObject`
            unsafe {
                native_api_1c::native_api_1c_core::ffi::destroy_component(
                    component,
                )
            }
        },
        quote! { 0 },
    );

    let names = ASCII_LOWER
        .iter()
        .take(extern_add_ins.components.len())
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join("|");
    let names_lit = LitStr::new(&names, Span::call_site());
    let get_class_names_body = catch_export(
        quote! {
            // the platform keeps the pointer, so the string has to be static
            const NAMES: &[u16] = &utf16_lit::utf16_null!(#names_lit);
            NAMES.as_ptr()
        },
        quote! { ::std::ptr::null() },
    );

    let result = quote! {
        pub static PLATFORM_CAPABILITIES: ::std::sync::atomic::AtomicI32 =
            ::std::sync::atomic::AtomicI32::new(-1);

        #[allow(non_snake_case)]
        #[unsafe(no_mangle)]
        pub extern "C" fn GetAttachType() -> native_api_1c::native_api_1c_core::ffi::AttachType {
            #get_attach_type_body
        }

        // SAFETY: callers pass null or a pointer to a component slot that is
        // null or was filled by `GetClassObject`
        #[allow(non_snake_case)]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn DestroyObject(
            component: *mut *mut ::std::ffi::c_void,
        ) -> ::std::ffi::c_long {
            #destroy_object_body
        }

        // SAFETY: callers pass a `name` that is null or a null-terminated
        // UTF-16 string, and a `component` that is null or writable
        #[allow(non_snake_case)]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn GetClassObject(
            name: *const u16,
            component: *mut *mut ::std::ffi::c_void,
        ) -> ::std::ffi::c_long {
            // the user's constructor expressions are expanded in this safe
            // function, outside any unsafe context; it takes only safe values,
            // so calling it from those expressions cannot cause UB
            fn __native_api_1c_get_class_object(
                #first: u16,
                #second: u16,
                #slot: &mut *mut ::std::ffi::c_void,
            ) -> ::std::ffi::c_long {
                #create_by_alias
                0
            }
            #get_class_object_body
        }

        #[allow(non_snake_case)]
        #[unsafe(no_mangle)]
        pub extern "C" fn GetClassNames() -> *const u16 {
            #get_class_names_body
        }
    };

    result.into()
}

/// Body of an exported function: a panic in `body`, or in the destructor of
/// its payload, turns into `default` instead of reaching the FFI boundary
fn catch_export(body: TokenStream, default: TokenStream) -> TokenStream {
    quote! {
        match ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
            #body
        })) {
            ::std::result::Result::Ok(value) => value,
            ::std::result::Result::Err(payload) => {
                // the payload's destructor is arbitrary code and may panic
                let dropped = ::std::panic::catch_unwind(
                    ::std::panic::AssertUnwindSafe(move || {
                        ::std::mem::drop(payload)
                    }),
                );
                if let ::std::result::Result::Err(nested) = dropped {
                    // dropping this one could panic again, without end
                    ::std::mem::forget(nested);
                }
                #default
            }
        }
    }
}
