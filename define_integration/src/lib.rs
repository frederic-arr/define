use define::Define;
use syn::Expr;

#[derive(Debug, Define)]
#[define(attributes(desert, from))]
struct Container {
    pattern: Expr,
    // test: Option<Expr>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named() {
        let input = r#"
            #[derive(Debug, Desert)]
            #[desert(pattern = "some regex")]
            struct Whatever;
        "#;

        let input = syn::parse_str(input).unwrap();
        let container = Container::extract_attributes(&input).unwrap();
        dbg!(&container);

        assert_eq!(
            container.pattern,
            syn::parse_str::<Expr>("\"some regex\"").unwrap()
        );
    }

    // #[test]
    // fn flatten() {
    //     let input = r#"
    //         #[derive(Debug, Desert)]
    //         #[desert("some regex")]
    //         struct Whatever;
    //     "#;

    //     let input = syn::parse_str(input).unwrap();
    //     let container = Container::extract_attributes(&input).unwrap();

    //     assert_eq!(
    //         container.pattern,
    //         syn::parse_str::<Expr>("\"some regex\"").unwrap()
    //     );
    // }
}
