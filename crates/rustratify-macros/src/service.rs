//! AgentService derive macro implementation

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

pub fn derive_agent_service_impl(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Find the field marked with #[sessions]
    let sessions_field = find_sessions_field(&input);

    let expanded = if let Some(_field_name) = sessions_field {
        quote! {
            impl #name {
                /// List all active session IDs
                pub async fn list_sessions(&self) -> rustboot_session::SessionResult<Vec<rustboot_session::SessionId>> {
                    // Note: This requires the store to implement a list method
                    // For now, return empty - implement based on your store
                    Ok(vec![])
                }
            }

            impl Default for #name {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    } else {
        // No #[sessions] field found, generate minimal impl
        quote! {
            impl Default for #name {
                fn default() -> Self {
                    Self::new()
                }
            }
        }
    };

    TokenStream::from(expanded)
}

fn find_sessions_field(input: &DeriveInput) -> Option<syn::Ident> {
    if let Data::Struct(data) = &input.data {
        if let Fields::Named(fields) = &data.fields {
            for field in &fields.named {
                for attr in &field.attrs {
                    if attr.path().is_ident("sessions") {
                        return field.ident.clone();
                    }
                }
            }
        }
    }
    None
}
