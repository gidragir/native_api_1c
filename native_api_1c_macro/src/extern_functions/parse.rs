use darling::FromMeta;
use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    Attribute,
    parse::{Parse, Parser},
    punctuated::Punctuated,
    spanned::Spanned,
    token::Comma,
};

#[derive(Debug)]
pub struct ExternAddInsDesc {
    pub components: Vec<ExternAddInComponentDesc>,
}

impl Parse for ExternAddInsDesc {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let parser = Punctuated::<syn::Expr, Comma>::parse_terminated(input)?;

        let components = parser
            .into_iter()
            .map(|expr| {
                let input: proc_macro::TokenStream =
                    expr.to_token_stream().into();
                ExternAddInComponentDesc::parse.parse(input)
            })
            .collect::<syn::Result<Vec<_>>>()?;

        Ok(ExternAddInsDesc { components })
    }
}

/// Arguments of `#[add_in_component(...)]`. They are validated, so that
/// mistakes are reported, but `extern_functions!` does not apply them yet
#[derive(FromMeta, Debug)]
struct ExternAddInComponentMeta {
    #[darling(rename = "name")]
    _name: Option<String>,
}

#[derive(Debug)]
pub struct ExternAddInComponentDesc {
    pub init_tkn: TokenStream,
}

impl Parse for ExternAddInComponentDesc {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let add_in_component_attrs = attrs
            .iter()
            .filter(|attr| attr.path().is_ident("add_in_component"))
            .collect::<Vec<_>>();
        if let Some(extra_attr) = add_in_component_attrs.get(1) {
            return Err(syn::Error::new(
                extra_attr.span(),
                "at most one `add_in_component` attribute is allowed",
            ));
        }
        if let Some(attr) = add_in_component_attrs.first() {
            ExternAddInComponentMeta::from_meta(&attr.meta)
                .map_err(|err| syn::Error::from(err.with_span(attr)))?;
        }

        let init_tkn = input.call(TokenStream::parse)?;

        Ok(ExternAddInComponentDesc { init_tkn })
    }
}
