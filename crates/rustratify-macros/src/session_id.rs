//! session_id! macro implementation

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Ident};

pub fn session_id_impl(input: TokenStream) -> TokenStream {
    let name = parse_macro_input!(input as Ident);

    let expanded = quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct #name(u64);

        impl #name {
            /// Create a new session ID
            pub fn new(id: u64) -> Self {
                Self(id)
            }

            /// Get the inner ID value
            pub fn id(&self) -> u64 {
                self.0
            }
        }

        impl std::fmt::Display for #name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}({})", stringify!(#name), self.0)
            }
        }

        impl From<u64> for #name {
            fn from(id: u64) -> Self {
                Self(id)
            }
        }

        impl From<#name> for u64 {
            fn from(id: #name) -> u64 {
                id.0
            }
        }
    };

    TokenStream::from(expanded)
}
