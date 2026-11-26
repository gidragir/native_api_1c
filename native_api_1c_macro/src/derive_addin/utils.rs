use proc_macro2::{LexError, TokenStream};
use quote::quote;
use syn::{Ident, spanned::Spanned};

use super::parsers::ParamType;

pub mod macros {
    macro_rules! tkn_err_inner {
        ($str:expr, $span:expr) => {{
            let err_inner: darling::Error =
                darling::Error::custom($str).with_span($span);
            err_inner
        }};
    }

    macro_rules! tkn_err {
        ($str:expr, $span:expr) => {
            Err(crate::derive_addin::utils::macros::tkn_err_inner!(
                $str, $span
            ))
        };
    }

    pub(crate) use tkn_err;
    pub(crate) use tkn_err_inner;
}

const IDENT_OPTION_ERR: &str = "Unable to get ident from option";

pub fn ident_option_to_darling_err(
    ident: Option<&Ident>,
) -> Result<&Ident, darling::Error> {
    ident.ok_or_else(|| darling::Error::custom(IDENT_OPTION_ERR))
}

pub fn str_literal_token<T>(
    str_literal: &str,
    err_ident: &T,
) -> Result<proc_macro2::TokenStream, darling::Error>
where
    T: Spanned,
{
    format!(r#""{}""#, str_literal)
        .parse()
        .map_err(|e: LexError| {
            darling::Error::custom(format!(
                "Unable to parse string literal: {}",
                e
            ))
            .with_span(err_ident)
        })
}

pub fn expr_to_os_value(
    expr: &TokenStream,
    ty: &ParamType,
    string_nil: bool,
) -> proc_macro2::TokenStream {
    let utils = quote! {native_api_1c::native_api_1c_core::ffi::string_utils};
    // `string_nil` marks returned strings and parameter defaults: the platform
    // gets them NUL-terminated on Windows only
    let os_string_value = if string_nil {
        quote! {
            if cfg!(windows) {
                #utils::os_string_nil(&#expr.clone())
            } else {
                #utils::os_string(&#expr.clone())
            }
        }
    } else {
        quote! {#utils::os_string(&#expr.clone())}
    };
    match ty {
        ParamType::String => quote! {
            {
                let _ = "expr_to_os_value: specific case for String";
                #ty(#os_string_value.into())
            }
        },
        _ => quote! {
            {
                let _ = "expr_to_os_value: generic case";
                #ty(#expr.clone().into())
            }
        },
    }
}

pub fn expr_from_os_value(
    expr: &TokenStream,
    ty: &ParamType,
) -> proc_macro2::TokenStream {
    match ty {
        ParamType::String => quote! {
            {
                let _ = "expr_from_os_value: specific case for String";
                match &#expr {
                    #ty(val) => {
                        Ok(native_api_1c::native_api_1c_core::ffi::string_utils::from_os_string(&val))
                    },
                    _ => Err(()),
                }?.clone()
            }
        },
        ParamType::Blob => quote! {
            {
                let _ = "expr_from_os_value: specific case for Blob";
                match &#expr {
                    #ty(val) => {
                        Ok(val)
                    },
                    _ => Err(()),
                }?.clone()
            }
        },
        _ => quote! {
            {
                let _ = "expr_from_os_value: generic case";
                match #expr {
                    #ty(val) => {
                        Ok(val)
                    },
                    _ => Err(()),
                }?.clone()
            }
        },
    }
}
