# zerodds-derive

`derive(DdsType)` and `derive(WireRepr)` for
[`zerodds-codec`](https://docs.rs/zerodds-codec), which re-exports both, as
the facade [`zerodds`](https://docs.rs/zerodds) does with its feature
`derive`. Depend on `zerodds` (or `zerodds-codec`), not on this crate.

The expansion names `zerodds-codec` by the path the crate being compiled
knows it by (GitHub #80), read from its manifest: `zerodds-codec` among the
dependencies, also renamed with `package = "…"`, is `::zerodds_codec` (or
the new name); else the facade `zerodds` is `::zerodds::codec`; else
`::zerodds_codec`. `#[dds(crate = "…")]` and `#[wire(crate = "…")]` name the
path as written, for a crate that reaches the codec through a crate of its
own.

- `derive(DdsType)` on a struct with named fields: a DDS topic type defined
  in Rust. Attributes mirror the IDL annotations: on the struct `name`,
  `extensibility`, `autoid`, `nested`, `codec = "manual"`; on a field `key`,
  `id`, `hashid`, `bound`, `name`, `optional`, `with`, `idl = "octet"`
  (a `u8` is IDL `uint8` unless the field says `octet`; see below).
- The TypeObjects are formed when the program runs, in the form of the
  participant's `wire.codec_dialect` and `xtypes.*` settings: under
  `cyclone` the form of Cyclone DDS's `idlc`.
- `derive(DdsType)` on a field-less enum: an IDL `enum`, with `name` and
  `bit_bound`, and `name` and `value` on a variant; it also serves as a
  union's discriminator type.
- `derive(DdsType)` on an enum whose variants carry data: an IDL `union`.
  On the enum, beside the struct's attributes, `discriminator = "Type"`,
  which is required (an IDL union names its discriminator's type, IDL 4.2
  §7.4.1.4.4.4.2; a union without it does not compile, GitHub #82), and,
  with `discriminator = "u8"`, `discriminator_idl = "octet"` (see below); on a variant `case = label` or `case = [label, …]`,
  `default`, `no_member`, `id`, `hashid`, `name`, `bound`, `idl`. A variant `V(T)` holds the
  branch; `V(D, T)` also holds the discriminator, which a case with several
  labels and the `default:` case need.
- Variants of one IDL name (`name = "bcd"` on each) share one branch
  (GitHub #96): each `V(T)` with one `case = label`, of one type and with
  the same `id`, `hashid`, `bound` and `idl`, they are one member with all
  their labels in the order of the variants, `case B: case C: case D:
  string bcd;`. A variant goes out under its own label and each label reads back
  as its variant; variants of one name that differ otherwise are a compile
  error.
- `#[dds(parent)]` on a field: the struct derives from the struct the
  field holds (GitHub #81), `struct Cat : Animal` in IDL (DDS-XTypes 1.3
  §7.2.2.4.5, bound as in §7.5.1.4.1.3). The field is no member; the
  base's members go first on the wire, the key is the base's, and the base
  has the derived struct's extensibility. A second `parent`, another item
  beside it, a `key` field beside it and a type parameter as the base are
  compile errors, and so are a base of another extensibility and one that
  is no struct of `derive(DdsType)`.
- `#[dds(from = "P", into = "P")]` or `#[dds(try_from = "P", into = "P")]`
  on a struct or an enum (GitHub #97), as serde's: the type is written and
  read as `P`, a struct or union of `derive(DdsType)`, and is the IDL type
  `P` is (description, IDL, TypeIdentifier and TypeObject, DCPS
  constants, octets, key, filter values, use as a member). It writes
  through `From<&T> for P`, without a clone, and reads through `From<P>`
  or `TryFrom<P>`, whose refusal refuses the sample. Items that describe
  an IDL type stand on `P` and are refused beside them; `P` is at least as
  visible as the type. Such a type is no base: `#[dds(parent)]` of it is a
  compile error.
- Generic types (one IDL type per instantiation, the name from a template
  such as `"app::Pair_{T}"`) and borrowed fields (`&'a str`, `&'a [u8]`,
  `Cow<'a, …>`, lent out of the received sample by the codec API).
- `derive(WireRepr)` with `#[wire(idl = "string")]`: a checked type read
  through `FromStr` and written through `Display`; with an IDL
  primitive (`#[wire(idl = "uint32")]`), read through `TryFrom<u32>` and
  written through `Into<u32>`.
- Names are IDL names (IDL 4.2 §7.2.3): an ASCII letter, then ASCII
  letters, digits and `_`; a type's name is a scoped name such as
  `app::Track`. One leading `_` is the escape of IDL 4.2 §7.2.3.2 and no
  part of the name, as the IDL front end reads it: a field `_reserved` is
  the member `reserved`. `_` and `__x` are refused; `name = "…"` gives
  such a field another name.
- The attributes are read with [darling](https://docs.rs/darling); an
  item a place does not take is a compile error at the item. Each
  attribute is given once per place (the type, a field, a variant), in one
  `#[dds(…)]` or across several; `#[dds(name = "a", name = "b")]` is a
  compile error at the second `name = …`. Every trait impl of the
  expansion carries `#[automatically_derived]`.

## Rust type and IDL type

A member's IDL type comes from its Rust type. `Pair<u8>` of a generic
`Pair<T>` is named `Pair_uint8`.

| Rust | IDL |
|---|---|
| `bool` | `boolean` |
| `u8` | `uint8` (`TK_UINT8`); `octet` (`TK_BYTE`) with `#[dds(idl = "octet")]` |
| `i8` | `int8` (`TK_INT8`) |
| `i16`, `u16` | `short`, `unsigned short` |
| `i32`, `u32` | `long`, `unsigned long` |
| `i64`, `u64` | `long long`, `unsigned long long` |
| `f32`, `f64` | `float`, `double` |
| `char` | `char` |
| `core::num::NonZero<T>` | the IDL type of `T` |
| `String`, `&str`, `Cow<str>` | `string`; `string<N>` with `bound = N` |
| `Vec<T>` | `sequence<T>`; `Vec<u8>` is `sequence<uint8>` |
| `&[u8]`, `Cow<[u8]>` | `sequence<uint8>` |
| `[T; N]` | the array `T x[N]` |
| `Option<T>` | `@optional T` |
| `core::time::Duration`, `std::time::SystemTime` | `DDS::Duration_t`, `DDS::Time_t` |
| a type with `derive(DdsType)` | its IDL name |
| a type with `derive(WireRepr)` | the type `#[wire(idl = "…")]` names; `octet` and `uint8` both hold a `u8` |
| a union discriminator `u8` | `switch (uint8)`; `switch (octet)` with `#[dds(discriminator_idl = "octet")]` |

`#[dds(idl = "octet")]` on a field or a union branch makes its `u8`, or the
elements of a `Vec`, an array, a `&[u8]`, a `Cow<[u8]>` or an `Option` of
`u8`, IDL `octet`. DDS-XTypes 1.3 keeps `octet` and `uint8` apart, and a
type with one is not assignable to a type with the other, so a field whose
peer's IDL says `octet` or `sequence<octet>` (a byte buffer in many
existing IDL files) needs it. `#[dds(idl = "uint8")]` says the default. On
a field that holds no `u8` either is refused when the type's model is built.
The octets on the wire are the same for both. Until projector #14231
(GitHub #88) a `u8` was `octet`.

`#[dds(discriminator = "u8", discriminator_idl = "octet")]` on a union makes
its discriminator IDL `octet`: `union U switch (octet)`, for a peer whose
IDL declares it so (projector #14233). `discriminator_idl = "uint8"` says the
default. On a union whose discriminator is not written `u8` (also
`core::primitive::u8`), an alias of `u8` included, on a struct and on an
IDL `enum` the attribute is a compile error.

License: Apache-2.0
