// Copyright (c) The Nanoid Provider for Terraform authors
// SPDX-License-Identifier: MPL-2.0

mod impls;

pub use define_derive::Define;

pub trait Value<T>: Sized {
    fn try_parse(input: syn::parse::ParseStream) -> syn::Result<T>;

    fn missing(input: syn::parse::ParseStream, field: &'static str) -> syn::Result<T> {
        Err(syn::Error::new(
            input.span(),
            format!("missing field `{field}`"),
        ))
    }

    fn duplicate(meta: &syn::meta::ParseNestedMeta, field: &'static str) -> syn::Result<T> {
        Err(meta.error(format!("duplicate field `{field}`")))
    }
}

// use syn::{Expr, Ident};

// #[derive(Define)]
// #[define(attributes(define))]
// struct Container {
//     #[define(ident)]
//     ident: Ident,

//     #[define(other, default = container_pattern_default)]
//     pattern: Expr,

//     // #[define(data)]
//     // data: DefineData<Variant, Field>,
// }

// #[derive(Define)]
// struct Variant {
//     #[define(ident)]
//     ident: Ident,

//     #[define(fields)]
//     fields: Vec<Field>,

//     #[define(other, default = variant_pattern_default)]
//     pattern: Expr,
// }

// #[derive(Define)]
// struct Field {
//     #[define(ident)]
//     ident: Ident,

//     #[define(ty)]
//     ty: Type,

//     #[define(other, default = field_pattern_default)]
//     pattern: Expr,

//     #[define(default = field_with_default)]
//     with: ExprPath,
// }

// fn container_pattern_default(ident: Ident, ty: Ty) -> ! {}
// fn variant_pattern_default(ident: Ident, ty: Ty) -> ! {}
// fn field_pattern_default(ident: Ident, ty: Ty) -> ! {}
// fn field_with_default(ident: Ident, ty: Ty) -> ! {}
