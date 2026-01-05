//! Provider derive macro implementation

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Expr, ExprLit, Lit, Meta};

pub fn derive_provider_impl(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Extract provider name from #[provider(name = "...")]
    let provider_name = extract_provider_name(&input)
        .unwrap_or_else(|| name.to_string().to_lowercase());

    let expanded = quote! {
        impl rustratify::Provider for #name {
            fn name(&self) -> &'static str {
                #provider_name
            }
        }
    };

    TokenStream::from(expanded)
}

fn extract_provider_name(input: &DeriveInput) -> Option<String> {
    for attr in &input.attrs {
        if attr.path().is_ident("provider") {
            if let Meta::List(meta_list) = &attr.meta {
                // Parse the tokens inside the attribute
                if let Ok(nv) = syn::parse2::<syn::MetaNameValue>(meta_list.tokens.clone()) {
                    if nv.path.is_ident("name") {
                        if let Expr::Lit(ExprLit {
                            lit: Lit::Str(lit), ..
                        }) = &nv.value
                        {
                            return Some(lit.value());
                        }
                    }
                }
            }
        }
    }
    None
}
