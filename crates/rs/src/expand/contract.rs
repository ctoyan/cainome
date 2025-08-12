use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::Ident;

use super::utils;

pub struct CairoContract;

impl CairoContract {
    pub fn expand(contract_name: Ident, contract_derives: &[String]) -> TokenStream2 {
        let snrs_types = utils::snrs_types();

        let mut internal_derives = vec![];
        for d in contract_derives {
            internal_derives.push(utils::str_to_type(d));
        }

        let q = quote! {
            /// Simple contract helper for serialization only (no blockchain interaction)
            #[derive(#(#internal_derives,)*)]
            pub struct #contract_name {
                pub address: #snrs_types::Felt,
            }

            impl #contract_name {
                pub fn new(address: #snrs_types::Felt) -> Self {
                    Self { address }
                }

                pub fn set_contract_address(&mut self, address: #snrs_types::Felt) {
                    self.address = address;
                }
            }
        };

        q
    }
}
