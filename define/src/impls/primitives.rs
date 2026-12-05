// Copyright (c) The Nanoid Provider for Terraform authors
// SPDX-License-Identifier: MPL-2.0

use super::impl_value;
use crate::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use syn::parse::{Nothing, Parse, ParseStream};
use syn::{bracketed, parenthesized, LitBool, LitChar, LitFloat, LitInt, LitStr, Token};

impl<T> Value<Self> for Option<T>
where
    T: Value<T>,
{
    fn try_parse(input: ParseStream) -> syn::Result<Self> {
        if input.is_empty() {
            Ok(None)
        } else {
            T::try_parse(input).map(Some)
        }
    }

    fn missing(_input: ParseStream, _field: &'static str) -> syn::Result<Self> {
        Ok(None)
    }
}

impl<T> Value<Self> for Vec<T>
where
    T: Value<T> + Clone,
{
    fn try_parse(input: ParseStream) -> syn::Result<Self> {
        let content;
        bracketed!(content in input);
        let parsed = content
            .parse_terminated(|input| T::try_parse(input), Token![,])?
            .iter()
            .map(ToOwned::to_owned)
            .collect();

        Ok(parsed)
    }
}

impl Value<Self> for () {
    fn try_parse(input: ParseStream) -> syn::Result<Self> {
        let content;
        parenthesized!(content in input);
        content.parse::<Nothing>()?;
        Ok(())
    }
}

impl_value!(@impl _: input as bool => { LitBool::parse(input).map(|lit| lit.value()) });
impl_value!(@impl _: input as char => { LitChar::parse(input).map(|lit| lit.value()) });

impl_value!(@impl _: input as String => { <LitStr as Parse>::parse(input).map(|lit| lit.value()) });
impl_value!(@impl _: input as Box<str> => { <LitStr as Parse>::parse(input).map(|lit| lit.value().into_boxed_str()) });

impl_value!(@impl _: input as f32 => { LitFloat::parse(input)?.base10_parse() });
impl_value!(@impl _: input as f64 => { LitFloat::parse(input)?.base10_parse() });

impl_value!(@impl _: input as i8 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as i16 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as i32 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as i64 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as i128 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as isize => { LitInt::parse(input)?.base10_parse() });

impl_value!(@impl _: input as u8 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as u16 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as u32 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as u64 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as u128 => { LitInt::parse(input)?.base10_parse() });
impl_value!(@impl _: input as usize => { LitInt::parse(input)?.base10_parse() });

impl_value!(@impl <T>: input as Box<T> => { Ok(Self::new(T::try_parse(input)?)) });
impl_value!(@impl <T>: input as Cell<T> => { Ok(Self::new(T::try_parse(input)?)) });
impl_value!(@impl <T>: input as RefCell<T> => { Ok(Self::new(T::try_parse(input)?)) });
impl_value!(@impl <T>: input as Rc<T> => { Ok(Self::new(T::try_parse(input)?)) });
impl_value!(@impl <T>: input as Arc<T> => { Ok(Self::new(T::try_parse(input)?)) });
impl_value!(@impl <T>: input as Mutex<T> => { Ok(Self::new(T::try_parse(input)?)) });

impl_value!(@impl(T0,));
impl_value!(@impl(T0, T1,));
impl_value!(@impl(T0, T1, T2,));
impl_value!(@impl(T0, T1, T2, T3,));
impl_value!(@impl(T0, T1, T2, T3, T4,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7, T8,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11,));
impl_value!(@impl(T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12,));
