#![allow(dead_code)]
// Copyright (c) The Nanoid Provider for Terraform authors
// SPDX-License-Identifier: MPL-2.0

#![allow(unused_variables)]
#![allow(unused_assignments)]

use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::{parse_macro_input, Data, DeriveInput};

const DEFINE: &str = "define";
const ATTRIBUTES: &str = "attributes";

fn expand_derive_define(input: &DeriveInput) -> syn::Result<TokenStream> {
    let ident = &input.ident;
    let Data::Struct(ref data) = input.data else {
        // TODO: Support enums
        return Err(syn::Error::new_spanned(input, "expected struct"));
    };

    let mut attributes = vec![];
    for attr in &input.attrs {
        if !attr.path().is_ident(DEFINE) {
            continue;
        }

        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident(ATTRIBUTES) {
                meta.parse_nested_meta(|meta| {
                    let ident = meta.path.require_ident()?;
                    attributes.push(ident.clone());
                    Ok(())
                })?;

                return Ok(());
            }

            let path = meta.path.to_token_stream().to_string().replace(' ', "");
            Err(meta.error(format!("unknown container attribute `{path}`")))
        })?;
    }

    let attributes = attributes.iter().map(|ident| {
        let ident = ident.to_string();
        quote! { #ident }
    });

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
                let value = <#ty as ::define::Value::<#ty>>::try_parse(value)?;
                #ident = match #ident {
                    Some(_) => Some(<#ty as ::define::Value<#ty>>::duplicate(&meta, #name)?),
                    None => Some(value),
                };

                return Ok(());
            }
        }
    });

    let unwrap = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        let name = ident.to_string();
        let ty = &field.ty;
        quote! {
            let #ident = match #ident {
                Some(value) => value,
                None => <#ty as ::define::Value<#ty>>::missing(input, #name)?,
            };
        }
    });

    let fields = data.fields.iter().map(|field| {
        let ident = &field.ident.as_ref().unwrap();
        quote! {
            #ident,
        }
    });

    Ok(quote! {
        const _: () = {
            impl #ident {
                fn extract_attributes(input: syn::parse::ParseStream) -> syn::Result<Self> {
                    let derive_input = <syn::DeriveInput as syn::parse::Parse>::parse(input).unwrap();

                    #(#fields_options)*
                    for attr in &derive_input.attrs {
                        if !vec![#(#attributes),*].iter().any(|ident| attr.path().is_ident(ident)) {
                            continue;
                        }

                        attr.parse_nested_meta(|meta| {
                            #(#parse_meta)*

                            let path = quote::ToTokens::to_token_stream(&meta.path).to_string().replace(' ', "");
                            Err(meta.error(format!("unknown container attribute `{path}`")))
                        })?;
                    }

                    #(#unwrap)*

                    let this = Self {
                        #(#fields)*
                    };

                    Ok(this)
                }
            }
        };
    })
}

#[proc_macro_derive(Define, attributes(define))]
pub fn derive_define(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_derive_define(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
