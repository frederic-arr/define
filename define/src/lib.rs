pub use define_derive::Define;
use syn::parse::Parse;

macro_rules! impl_value {
    ($prefix:path [$($ty:ident)*]) => {
        paste::paste! {
            $(
                impl Value<$prefix::$ty> for $prefix::$ty {
                    fn try_parse(input: syn::parse::ParseStream) -> syn::Result<$prefix :: $ty> {
                        $prefix::$ty::parse(input)
                    }
                }
            )*
        }
    };

    // (tokens[$($ty:ident)*]) => {
    //     $(
    //         impl Value<syn::$ty> for syn::$ty {
    //             fn try_parse(input: syn::parse::ParseStream) -> syn::Result<syn::$ty> {
    //                 syn::token::$ty::parse(input)
    //             }
    //         }
    //     )*
    // };
}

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

impl<T> Value<Self> for Option<T>
where
    T: syn::parse::Parse,
{
    fn try_parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.is_empty() {
            Ok(None)
        } else {
            Ok(Some(T::parse(input)?))
        }
    }

    fn missing(_input: syn::parse::ParseStream, _field: &'static str) -> syn::Result<Self> {
        Ok(None)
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

impl_value!(syn::parse[Nothing]);

impl_value!(syn [
    Type
    Macro

    BinOp
    Expr
    FnArg
    ForeignItem
    GenericArgument
    GenericParam
    ImplItem
    Item
    Lit
    Member
    Meta
    RangeLimits
    ReturnType
    StaticMutability
    Stmt
    TraitBoundModifier
    TraitItem
    TypeParamBound
    UnOp
    UseTree
    Visibility
    WherePredicate
    Abi
    AngleBracketedGenericArguments
    Arm
    BareFnArg
    Block
    BoundLifetimes
    ConstParam
    DeriveInput
    ExprArray
    ExprAssign
    ExprAsync
    ExprAwait
    ExprBinary
    ExprBlock
    ExprBreak
    ExprCall
    ExprCast
    ExprClosure
    ExprConst
    ExprContinue
    ExprField
    ExprForLoop
    ExprIf
    ExprIndex
    ExprInfer
    ExprLet
    ExprLit
    ExprLoop
    ExprMacro
    ExprMatch
    ExprMethodCall
    ExprParen
    ExprPath
    ExprRange
    ExprReference
    ExprRepeat
    ExprReturn
    ExprStruct
    ExprTry
    ExprTryBlock
    ExprTuple
    ExprUnary
    ExprUnsafe
    ExprWhile
    ExprYield
    FieldValue
    FieldsNamed
    FieldsUnnamed
    File
    ForeignItemFn
    ForeignItemMacro
    ForeignItemStatic
    ForeignItemType
    Generics
    Ident
    ImplItemConst
    ImplItemFn
    ImplItemMacro
    ImplItemType
    Index
    ItemConst
    ItemEnum
    ItemExternCrate
    ItemFn
    ItemForeignMod
    ItemImpl
    ItemMacro
    ItemMod
    ItemStatic
    ItemStruct
    ItemTrait
    ItemTraitAlias
    ItemType
    ItemUnion
    ItemUse
    Label
    Lifetime
    LifetimeParam
    LitBool
    LitByte
    LitByteStr
    LitCStr
    LitChar
    LitFloat
    LitInt
    // LitStr
    MetaList
    MetaNameValue
    ParenthesizedGenericArguments
    PatType
    Path
    PathSegment
    Receiver
    Signature
    TraitBound
    TraitItemConst
    TraitItemFn
    TraitItemMacro
    TraitItemType
    TypeArray
    TypeBareFn
    TypeGroup
    TypeImplTrait
    TypeInfer
    TypeMacro
    TypeNever
    TypeParam
    TypeParen
    TypePath
    TypePtr
    TypeReference
    TypeSlice
    TypeTraitObject
    TypeTuple
    Variant
    WhereClause
]);

impl_value!(syn::token [
    Box
    Macro
    Type

    Abstract
    And
    AndAnd
    AndEq
    As
    Async
    At
    Auto
    Await
    Become
    Break
    Caret
    CaretEq
    Colon
    Comma
    Const
    Continue
    Crate
    Default
    Do
    Dollar
    Dot
    DotDot
    DotDotDot
    DotDotEq
    Dyn
    Else
    Enum
    Eq
    EqEq
    Extern
    FatArrow
    Final
    Fn
    For
    Ge
    Gt
    If
    Impl
    In
    LArrow
    Le
    Let
    Loop
    Lt
    Match
    Minus
    MinusEq
    Mod
    Move
    Mut
    Ne
    Not
    Or
    OrEq
    OrOr
    Override
    PathSep
    Percent
    PercentEq
    Plus
    PlusEq
    Pound
    Priv
    Pub
    Question
    RArrow
    Ref
    Return
    SelfType
    SelfValue
    Semi
    Shl
    ShlEq
    Shr
    ShrEq
    Slash
    SlashEq
    Star
    StarEq
    Static
    Struct
    Super
    Tilde
    Trait
    Try
    Typeof
    Underscore
    Union
    Unsafe
    Unsized
    Use
    Virtual
    Where
    While
    Yield
]);
