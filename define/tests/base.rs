// Copyright (c) The Nanoid Provider for Terraform authors
// SPDX-License-Identifier: MPL-2.0

use define::Define;

mod structs {
    use super::*;
    use quote::quote;
    use syn::parse::{ParseStream, Parser};
    use syn::{parse_str, ExprLit, Path};

    mod regular {
        use super::*;

        mod basic {
            use super::*;

            #[derive(Debug, Define)]
            #[define(attributes(desert))]
            struct Container {
                pattern: ExprLit,
            }

            #[test]
            fn present() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    #[desert(pattern = "some string")]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let container = Container::extract_attributes(input).unwrap();

                        assert_eq!(
                            container.pattern,
                            parse_str::<ExprLit>(r#""some string""#).unwrap()
                        );

                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }

            #[test]
            fn missing() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let err = Container::extract_attributes(input).unwrap_err();
                        assert_eq!(err.to_string(), "missing field `pattern`");
                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }

            #[test]
            fn duplicate() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    #[desert(pattern = "some string")]
                    #[desert(pattern = "another string")]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let err = Container::extract_attributes(input).unwrap_err();
                        assert_eq!(err.to_string(), "duplicate field `pattern`");
                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }

            #[test]
            fn wrong_type() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    #[desert(pattern = bob::test)]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let err = Container::extract_attributes(input).unwrap_err();
                        assert_eq!(err.to_string(), "expected literal");
                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }
        }

        mod optional {
            use super::*;
            #[derive(Debug, Define)]
            #[define(attributes(desert))]
            struct Container {
                with: Option<Path>,
            }

            #[test]
            fn some() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    #[desert(with = std::default::Default::default)]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let container = Container::extract_attributes(input).unwrap();

                        assert_eq!(
                            container.with,
                            Some(parse_str::<Path>("std::default::Default::default").unwrap())
                        );
                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }

            #[test]
            fn none() {
                let input = quote! {
                    #[derive(Debug, Desert)]
                    #[desert()]
                    struct Whatever;
                };

                Parser::parse2(
                    |input: ParseStream<'_>| {
                        let container = Container::extract_attributes(input).unwrap();

                        assert_eq!(container.with, None);
                        Ok(())
                    },
                    input,
                )
                .unwrap();
            }
        }
    }
}
