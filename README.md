# Desere
Deserialize with RegEx

## Using derive
```rs
use desere::Desere;

#[derive(Desere)]
#[desere("==\\d+=={id}({is_tagged}) => {kind}")]
struct Object {
    id: u32,
    is_tagged: bool,
    kind: Kind,
}

#[derive(Desere)]
#[desere("[[[ {} ]]]")]
enum Kind {
    #[desere("STATIC")]
    Static,

    #[desere("DYNAMIC({value})")]
    Dynamic { value: u32 },
}

fn main() {
    let object = Object::desere("==0==1200(TRUE) => [[[ DYNAMIC(456) ]]]").unwrap();
    assert_eq!(object.id, 1200);
    assert_eq!(object.is_tagged, true);
    assert_eq!(object.kind, Kind::Dynamic { value: 456 });
}
```

## Attributes
### Container attributes
- `#[desere(pattern = "regex")]`  
  Search for the pattern in the string. If only a single item is given to `desere`, it will be used as the pattern.  
  You can use `{field_name}` for named fields, `{0}` for tutple fields, and `{}` for variants.

### Variant attributes
- `#[desere(pattern = "regex")]`  
  Search for the pattern in the string. If only a single item is given to `desere`, it will be used as the pattern.  
  You can use `{field_name}` for named fields, and `{0}` for tutple fields.

- `#[desere(other)]`  
  Use this variant as a fallback if the pattern is not found. A variant tagged `other` cannot have fields (either named or unnamed).

### Field attributes
- `#[desere(pattern = "regex")]`  
  Search for the pattern in the string. If only a single item is given to `desere`, it will be used as the pattern.  

- `#[desere(with = "path")]`  
  Use the deserialization method from the path.
