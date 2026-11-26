//! Attribute arguments parsed by `#[derive(darling::FromMeta)]`. The module
//! holds only these derived types, no hand-written code, because the
//! expansion of the derive contains `unreachable!()`
#![expect(
    clippy::unreachable,
    reason = "darling::FromMeta expansion emits unreachable!()"
)]

use darling::FromMeta;
use syn::Meta;

use super::{
    functions::FuncParamType,
    parsers::{ParamType, PropName},
};

/// Arguments of `#[add_in_prop(...)]`
#[derive(FromMeta, Debug)]
pub(crate) struct PropMeta {
    pub(crate) ty: ParamType,
    pub(crate) name: PropName,
    pub(crate) name_ru: PropName,
    pub(crate) readable: Option<()>,
    pub(crate) writable: Option<()>,
}

/// Arguments of `#[add_in_func(...)]`
#[derive(FromMeta, Debug)]
pub(crate) struct FuncHeadMeta {
    pub(crate) name: PropName,
    pub(crate) name_ru: PropName,
}

/// Arguments of `#[arg(...)]`
#[derive(FromMeta, Debug)]
pub(crate) struct FuncArgumentMeta {
    pub(crate) ident: Option<syn::Ident>,
    pub(crate) ty: FuncParamType,
    pub(crate) default: Option<Meta>,
    #[allow(dead_code)]
    pub(crate) as_in: Option<()>,
    pub(crate) as_out: Option<()>,
}

/// Arguments of `#[returns(...)]`
#[derive(FromMeta, Debug)]
pub(crate) struct FuncReturnMeta {
    pub(crate) ty: Option<ParamType>,
    pub(crate) result: Option<()>,
}

/// Arguments of `#[add_in_component(...)]`. They are validated, so that
/// mistakes are reported, but `extern_functions!` does not apply them yet
#[derive(FromMeta, Debug)]
pub(crate) struct ExternAddInComponentMeta {
    #[darling(rename = "name")]
    pub(crate) _name: Option<String>,
}
