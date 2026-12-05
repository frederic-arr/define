// Copyright (c) The Nanoid Provider for Terraform authors
// SPDX-License-Identifier: MPL-2.0

macro_rules! impl_value {
    (@impl _: $input:ident as $ty:ty => $block:block) => {
        ::paste::paste! {
            impl $crate::Value<$ty> for $ty {
                fn try_parse($input: ::syn::parse::ParseStream) -> ::syn::Result<$ty> $block
            }
        }
    };

    (@impl<T>: $input:ident as $ty:ty => $block:block) => {
        ::paste::paste! {
            impl<T> $crate::Value<$ty> for $ty where T: $crate::Value<T> {
                fn try_parse($input: ::syn::parse::ParseStream) -> ::syn::Result<$ty> $block
            }
        }
    };

    (@impl($($member:ident,)+)) => {
        ::paste::paste! {
            impl<$($member),+> $crate::Value<($($member,)+)> for ($($member,)+) where $($member: $crate::Value<$member>),* {
                fn try_parse(input: ::syn::parse::ParseStream) -> ::syn::Result<($($member,)+)> {
                    let content;
                    ::syn::parenthesized!(content in input);
                    ::std::result::Result::Ok(($($member::try_parse(&content)?,)+))
                }
            }
        }
    };

    (@impl for Parse: $prefix:path [$($ty:ident)*]) => {
        ::paste::paste! {
            $(
                impl_value!(@impl _: input as $prefix::$ty => { <$prefix::$ty as ::syn::parse::Parse>::parse(input) });
            )*
        }
    };
}

pub(super) use impl_value;
