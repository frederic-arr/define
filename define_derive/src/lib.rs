#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_assignments)]

use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

const DEFINE: &'static str = "define";
const ATTRIBUTES: &'static str = "attributes";

fn expand_derive_define(input: &DeriveInput) -> syn::Result<TokenStream> {
    let ident = &input.ident;
    let Data::Struct(ref data) = input.data else {
        return Err(syn::Error::new_spanned(input, "expected struct"));
    };

    for attr in &input.attrs {
        if !attr.path().is_ident(DEFINE) {
            continue;
        }

        let mut attributes = vec![];
        match &attr.meta {
            syn::Meta::Path(meta) => todo!(),
            syn::Meta::List(meta) => {
                let e = meta.parse_nested_meta(|meta| {
                    if meta.path.is_ident(ATTRIBUTES) {
                        meta.parse_nested_meta(|meta| {
                            let Some(ident) = meta.path.get_ident() else {
                                return Err(syn::Error::new_spanned(
                                    &meta.path,
                                    "expected identifier",
                                ));
                            };

                            attributes.push(ident.clone());
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
            }
            syn::Meta::NameValue(meta) => todo!(),
        }

        // dbg!(attributes);
    }

    let fields_options = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        let ty = &field.ty;
        quote! {
            let mut #ident = None::<#ty>;
        }
    });

    let parse_meta = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        let name = ident.to_string();
        let ty = &field.ty;
        quote! {
            if meta.path.is_ident(#name) {
                let value = meta.value()?;
                let value = <#ty as define::Parse>::parse(value)?;
                #ident = Some(value);
            }
        }
    });

    let unwrap = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        let name = ident.to_string();
        let ty = &field.ty;
        quote! {
            let #ident = <#ty as define::Parse>::expect(#name, #ident, &input)?;
        }
    });

    let fields = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        quote! {
            #ident,
        }
    });

    Ok(quote! {
        impl #ident {
            fn extract_attributes(input: &syn::DeriveInput) -> syn::Result<Self> {
                #(#fields_options)*
                for attr in &input.attrs {
                    attr.parse_nested_meta(|meta| {
                        #(#parse_meta)*
                        Ok(())
                    });
                }

                #(#unwrap)*

                let this = Self {
                    #(#fields)*
                };
                Ok(this)
            }
        }
    })
}

#[proc_macro_derive(Define, attributes(define))]
pub fn derive_define(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_derive_define(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
