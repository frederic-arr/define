pub use define_derive::Define;

pub trait Parse: Sized {
    fn parse(input: &syn::parse::ParseBuffer) -> syn::Result<Self>;

    fn expect(name: &str, value: Option<Self>, input: &syn::DeriveInput) -> syn::Result<Self> {
        value.ok_or_else(|| syn::Error::new_spanned(&input, format!("expected `{}`", name)))
    }
}

impl Parse for syn::Expr {
    fn parse(input: &syn::parse::ParseBuffer) -> syn::Result<Self> {
        input.parse()
    }
}

impl<T> crate::Parse for Option<T>
where
    T: syn::parse::Parse,
{
    fn parse(input: &syn::parse::ParseBuffer) -> syn::Result<Self> {
        if input.is_empty() {
            Ok(None)
        } else {
            Ok(Some(T::parse(input)?))
        }
    }

    fn expect(_name: &str, value: Option<Self>, _input: &syn::DeriveInput) -> syn::Result<Self> {
        Ok(value.unwrap_or_default())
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
