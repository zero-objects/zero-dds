// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! XTypes-related QoS policies (T17, T18).
//!
//! - [`TypeConsistencyEnforcement`] (DDS-XTypes 1.3 §7.6.3.4) —
//!   strictness level for assignability checks.
//! - [`DataRepresentationId`] (§7.6.3.1) — XCDR1/XCDR2 negotiation.

use alloc::vec::Vec;

/// Kind of the TypeConsistencyEnforcement (DDS-XTypes 1.3 §7.6.3.4.1,
/// Annex D `TypeConsistencyKind`). The specification defines exactly two
/// values; `force_type_validation` is a field of the policy of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeConsistencyKind {
    /// `DISALLOW_TYPE_COERCION`: writer and reader must support the same
    /// data type.
    DisallowTypeCoercion,
    /// `ALLOW_TYPE_COERCION`: the reader's type may be assignable from
    /// the writer's type without being the same.
    AllowTypeCoercion,
}

/// A `TypeConsistencyKind` value that Annex D does not define.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownTypeConsistencyKind(pub u32);

impl core::fmt::Display for UnknownTypeConsistencyKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "TypeConsistencyKind {} is not DISALLOW_TYPE_COERCION (0) or ALLOW_TYPE_COERCION (1)",
            self.0
        )
    }
}

#[cfg(feature = "std")]
impl std::error::Error for UnknownTypeConsistencyKind {}

impl TypeConsistencyKind {
    /// Wire value of Annex D (`DISALLOW_TYPE_COERCION` = 0,
    /// `ALLOW_TYPE_COERCION` = 1).
    #[must_use]
    pub const fn to_u32(self) -> u32 {
        match self {
            Self::DisallowTypeCoercion => 0,
            Self::AllowTypeCoercion => 1,
        }
    }

    /// Encode as the `unsigned short` XTypes 1.3 §7.6.3.4.3 declares.
    #[must_use]
    pub const fn to_u16(self) -> u16 {
        self.to_u32() as u16
    }

    /// Decode a wire value.
    ///
    /// # Errors
    /// [`UnknownTypeConsistencyKind`] for a value Annex D does not define.
    pub const fn from_u32(v: u32) -> Result<Self, UnknownTypeConsistencyKind> {
        match v {
            0 => Ok(Self::DisallowTypeCoercion),
            1 => Ok(Self::AllowTypeCoercion),
            other => Err(UnknownTypeConsistencyKind(other)),
        }
    }

    /// The `unsigned short` this kind is written as under `encoding`.
    #[must_use]
    pub const fn to_u16_in(self, encoding: TypeConsistencyKindEncoding) -> u16 {
        match encoding {
            TypeConsistencyKindEncoding::Specification => self.to_u16(),
            TypeConsistencyKindEncoding::OpenDdsLegacy => self.to_u16() + 1,
        }
    }

    /// Reads a wire value under `encoding`, leniently.
    ///
    /// `Specification`: 0 and 1 as Annex D numbers them; 2 as
    /// `ALLOW_TYPE_COERCION`, which is what a reader of OpenDDS before
    /// 3.35 means by it (`OpenDdsLegacy` below) when this side does not know
    /// the peer uses that numbering. `OpenDdsLegacy`: 1 and 2 as OpenDDS
    /// numbers them, 0 as Annex D's `DISALLOW_TYPE_COERCION` (OpenDDS
    /// `ParameterListConverter.cpp`, `decode_type_consistency_kind`, leaves
    /// it as it is). Any other value reads as `DISALLOW_TYPE_COERCION`, the
    /// stricter of the two.
    #[must_use]
    pub const fn from_u16_in(v: u16, encoding: TypeConsistencyKindEncoding) -> Self {
        match (encoding, v) {
            (TypeConsistencyKindEncoding::Specification, 1 | 2)
            | (TypeConsistencyKindEncoding::OpenDdsLegacy, 2) => Self::AllowTypeCoercion,
            _ => Self::DisallowTypeCoercion,
        }
    }
}

/// How `TypeConsistencyKind` is numbered in PID_TYPE_CONSISTENCY_ENFORCEMENT
/// (0x0074).
///
/// OpenDDS before 3.35 declares `DISALLOW_TYPE_COERCION = 1` and
/// `ALLOW_TYPE_COERCION = 2` (`dds/DdsDcpsCore.idl` of 3.34.0), one more
/// than Annex D. OpenDDS 3.35 numbers them as Annex D does, announces that
/// with the bit `PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND` (0x10) of
/// `PID_OPENDDS_PARTICIPANT_FLAGS` (0xB005) in its SPDP announcement, and
/// reads the old numbering from an OpenDDS participant without that bit;
/// with `UseLegacyTypeConsistencyKind` it writes the old numbering and
/// leaves the bit off (OpenDDS `RtpsDiscoveryConfig.cpp`,
/// `participant_flags`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TypeConsistencyKindEncoding {
    /// Annex D: `DISALLOW_TYPE_COERCION` = 0, `ALLOW_TYPE_COERCION` = 1.
    #[default]
    Specification,
    /// OpenDDS before 3.35: `DISALLOW_TYPE_COERCION` = 1,
    /// `ALLOW_TYPE_COERCION` = 2.
    OpenDdsLegacy,
}

impl TypeConsistencyKindEncoding {
    /// The spelling of the setting `xtypes.type_consistency_kind_encoding`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Specification => "specification",
            Self::OpenDdsLegacy => "opendds-legacy",
        }
    }

    /// Reads the spelling.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "specification" => Some(Self::Specification),
            "opendds-legacy" => Some(Self::OpenDdsLegacy),
            _ => None,
        }
    }
}

/// TypeConsistencyEnforcement QoS-Policy (DDS-XTypes 1.3 §7.6.3.4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeConsistencyEnforcement {
    /// Kind.
    pub kind: TypeConsistencyKind,
    /// IgnoreSequenceBounds — allows different bound values.
    pub ignore_sequence_bounds: bool,
    /// IgnoreStringBounds.
    pub ignore_string_bounds: bool,
    /// IgnoreMemberNames (match per @id, not per name).
    pub ignore_member_names: bool,
    /// PreventTypeWidening (block narrowing results).
    pub prevent_type_widening: bool,
    /// `force_type_validation`: both sides must announce a TypeObject
    /// (§7.6.3.4.1).
    pub force_type_validation: bool,
}

impl Default for TypeConsistencyEnforcement {
    fn default() -> Self {
        Self {
            // Default of the policy when it is present (§7.6.3.4.1).
            kind: TypeConsistencyKind::AllowTypeCoercion,
            ignore_sequence_bounds: true,
            ignore_string_bounds: true,
            ignore_member_names: false,
            prevent_type_widening: false,
            force_type_validation: false,
        }
    }
}

impl TypeConsistencyEnforcement {
    /// The policy of an endpoint whose announcement carries none.
    ///
    /// DDS-XTypes 1.3 §7.6.3.4.1: when the Service observes in the
    /// built-in topic data of a remote endpoint "that no
    /// TypeConsistencyEnforcementQosPolicy value is provided […] it shall
    /// assume a kind of DISALLOW_TYPE_COERCION". The four options then
    /// "are treated as though prevent_type_widening is set to true and the
    /// others are set to false"; `force_type_validation` keeps its default.
    #[must_use]
    pub const fn not_announced() -> Self {
        Self {
            kind: TypeConsistencyKind::DisallowTypeCoercion,
            ignore_sequence_bounds: false,
            ignore_string_bounds: false,
            ignore_member_names: false,
            prevent_type_widening: true,
            force_type_validation: false,
        }
    }

    /// Encode per XTypes 1.3 §7.6.3.4.3:
    ///
    /// ```text
    /// struct TypeConsistencyEnforcementQosPolicy {
    ///     TypeConsistencyKind kind;        // unsigned short, 2 bytes
    ///     boolean ignore_sequence_bounds;  // 1 byte
    ///     boolean ignore_string_bounds;    // 1 byte
    ///     boolean ignore_member_names;     // 1 byte
    ///     boolean prevent_type_widening;   // 1 byte
    ///     boolean force_type_validation;   // 1 byte
    /// };
    /// ```
    ///
    /// `TypeConsistencyKind` is an `unsigned short` and not a `long`, so
    /// the body is 7 octets and PID_TYPE_CONSISTENCY_ENFORCEMENT (0x0074)
    /// carries it in a parameter of length 8.
    ///
    /// Measured rather than deduced. The recorded SEDP subscriptions of
    /// two vendors — `crates/discovery/tests/fixtures/vendor-discovery/`,
    /// RTI Connext 7.7.0 and Fast DDS — both write PID 0x0074 with
    /// length 8 and the identical body
    ///
    /// ```text
    /// 01 00  01 01 00 00 00  00
    /// kind   seq str mem wid val  pad
    /// ```
    ///
    /// which is `ALLOW_TYPE_COERCION` and the five specified defaults of
    /// §7.6.3.4.1. Reading `kind` as a `u32` — which this function did
    /// until the PID was wired up — takes `01 00 01 01` off those bytes
    /// and lands on `DisallowTypeCoercion` with the booleans shifted by
    /// two.
    #[must_use]
    pub fn to_bytes_le(self) -> Vec<u8> {
        self.to_bytes(true)
    }

    /// Encode in the given byte order. See [`Self::to_bytes_le`].
    #[must_use]
    pub fn to_bytes(self, little_endian: bool) -> Vec<u8> {
        self.to_bytes_in(little_endian, TypeConsistencyKindEncoding::Specification)
    }

    /// Encode in the given byte order with `kind` numbered as `encoding`
    /// says ([`TypeConsistencyKindEncoding`]).
    #[must_use]
    pub fn to_bytes_in(
        self,
        little_endian: bool,
        encoding: TypeConsistencyKindEncoding,
    ) -> Vec<u8> {
        let kind = self.kind.to_u16_in(encoding);
        let mut out = Vec::with_capacity(8);
        out.extend_from_slice(&if little_endian {
            kind.to_le_bytes()
        } else {
            kind.to_be_bytes()
        });
        out.push(u8::from(self.ignore_sequence_bounds));
        out.push(u8::from(self.ignore_string_bounds));
        out.push(u8::from(self.ignore_member_names));
        out.push(u8::from(self.prevent_type_widening));
        out.push(u8::from(self.force_type_validation));
        out.push(0); // padding to the 4-byte boundary.
        out
    }

    /// Decode, little-endian. See [`Self::from_bytes`].
    #[must_use]
    pub fn from_bytes_le(bytes: &[u8]) -> Self {
        Self::from_bytes(bytes, true)
    }

    /// Decode in the given byte order. A field the parameter is too
    /// short to carry keeps its §7.6.3.4.1 default, which is what
    /// §9.6.3.1 says an absent policy means.
    ///
    /// A `kind` that Annex D does not define: `2` reads as
    /// `ALLOW_TYPE_COERCION`, the value OpenDDS before 3.35 gives it (its
    /// `dds/DdsDcpsCore.idl` numbers `DISALLOW_TYPE_COERCION = 1` and
    /// `ALLOW_TYPE_COERCION = 2`, one more than Annex D; measured: an
    /// OpenDDS 3.35.0-dev reader, built before OpenDDS #5299, whose policy
    /// sets `ignore_member_names` announces `02 00 01 01 01 00 00 00`);
    /// any other as `DISALLOW_TYPE_COERCION`, the stricter of the two.
    /// The booleans after it are read either way. A caller that has to
    /// tell the cases apart uses [`Self::try_from_bytes`]; one that knows
    /// the peer numbers the kind as OpenDDS before 3.35 does uses
    /// [`Self::from_bytes_in`].
    ///
    /// OpenDDS writes PID 0x0074 only for a reader whose policy differs
    /// from OpenDDS's default (`ParameterListConverter.cpp`,
    /// `not_default`), which is §7.6.3.4.1's default; a reader at the
    /// default announces none.
    ///
    /// A value longer than eight octets is read as far as this type has
    /// members. DDS-XTypes 1.4 Beta 1 appends `ignore_literal_names`,
    /// `ignore_units`, `ignore_unspecified_units`, `ignore_ranges` and
    /// `use_xtypes_1_3_union_assignability` (§7.6.3.4.1) to the
    /// `@appendable` structure; an APPENDABLE type and one with members
    /// appended to its end "may remain assignable" (XTypes 1.3 §7.2.3), so
    /// the members after `force_type_validation` are left unread.
    #[must_use]
    pub fn from_bytes(bytes: &[u8], little_endian: bool) -> Self {
        Self::from_bytes_in(
            bytes,
            little_endian,
            TypeConsistencyKindEncoding::Specification,
        )
    }

    /// Decode in the given byte order with `kind` numbered as `encoding`
    /// says, leniently as [`TypeConsistencyKind::from_u16_in`] reads it.
    /// The rest as [`Self::from_bytes`].
    #[must_use]
    pub fn from_bytes_in(
        bytes: &[u8],
        little_endian: bool,
        encoding: TypeConsistencyKindEncoding,
    ) -> Self {
        let [k0, k1, ..] = *bytes else {
            return Self::default();
        };
        let kind = if little_endian {
            u16::from_le_bytes([k0, k1])
        } else {
            u16::from_be_bytes([k0, k1])
        };
        Self::with_flags_of(bytes, TypeConsistencyKind::from_u16_in(kind, encoding))
    }

    /// `kind`, and the five booleans the parameter carries after its first
    /// two octets; one it is too short to carry keeps its §7.6.3.4.1 default.
    fn with_flags_of(bytes: &[u8], kind: TypeConsistencyKind) -> Self {
        let d = Self::default();
        Self {
            kind,
            ignore_sequence_bounds: bytes.get(2).map_or(d.ignore_sequence_bounds, |b| *b != 0),
            ignore_string_bounds: bytes.get(3).map_or(d.ignore_string_bounds, |b| *b != 0),
            ignore_member_names: bytes.get(4).map_or(d.ignore_member_names, |b| *b != 0),
            prevent_type_widening: bytes.get(5).map_or(d.prevent_type_widening, |b| *b != 0),
            force_type_validation: bytes.get(6).map_or(d.force_type_validation, |b| *b != 0),
        }
    }

    /// Decode in the given byte order and refuse a `kind` that Annex D
    /// does not define. Fields the parameter is too short to carry keep
    /// their §7.6.3.4.1 defaults.
    ///
    /// # Errors
    /// [`UnknownTypeConsistencyKind`] for a `kind` other than 0 and 1.
    pub fn try_from_bytes(
        bytes: &[u8],
        little_endian: bool,
    ) -> Result<Self, UnknownTypeConsistencyKind> {
        if bytes.len() < 2 {
            return Ok(Self::default());
        }
        // Infallible: len >= 2 checked above.
        let k = [bytes[0], bytes[1]];
        let kind = TypeConsistencyKind::from_u32(u32::from(if little_endian {
            u16::from_le_bytes(k)
        } else {
            u16::from_be_bytes(k)
        }))?;
        Ok(Self::with_flags_of(bytes, kind))
    }
}

/// Data-Representation-ID (§7.6.3.1.1).
#[repr(i16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataRepresentationId {
    /// XCDR version 1 (classic).
    Xcdr1 = 0,
    /// XML representation.
    Xml = 1,
    /// XCDR version 2. Not the default: the default is `[XCDR]`
    /// (§7.6.3.1.1).
    Xcdr2 = 2,
}

impl DataRepresentationId {
    /// Tries to map an i16 to a known representation.
    #[must_use]
    pub const fn from_i16(v: i16) -> Option<Self> {
        match v {
            0 => Some(Self::Xcdr1),
            1 => Some(Self::Xml),
            2 => Some(Self::Xcdr2),
            _ => None,
        }
    }
}

/// Result of a data representation negotiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepresentationNegotiation {
    /// Common value found.
    Accepted(DataRepresentationId),
    /// No overlap.
    NoOverlap,
}

/// As DCPS §2.2.3 describes: the writer offers representations, the reader
/// accepts a list. Match = the first writer choice present in the reader
/// list.
///
/// **An empty list is not an empty set.** XTypes 1.3 §7.6.3.1: "The
/// default value of the `DataRepresentationQosPolicy` shall be an empty
/// list of preferences. An empty list of preferences shall be taken to
/// be equivalent to a list containing the single element XCDR."
///
/// Reading it as an empty set is what this did, and the consequence was
/// not subtle: two endpoints that both leave the policy at its default
/// offer nothing and accept nothing, so `NoOverlap` — the answer this
/// function gave for the pair the specification calls the default.
/// `XCDR` there is `DataRepresentationId::Xcdr1`, the identifier value
/// zero of Table 60.
#[must_use]
pub fn negotiate_representation(
    writer_offered: &[i16],
    reader_accepted: &[i16],
) -> RepresentationNegotiation {
    /// §7.6.3.1's substitution for an empty list of preferences.
    const DEFAULT: [i16; 1] = [DataRepresentationId::Xcdr1 as i16];
    let offered = if writer_offered.is_empty() {
        &DEFAULT[..]
    } else {
        writer_offered
    };
    let accepted = if reader_accepted.is_empty() {
        &DEFAULT[..]
    } else {
        reader_accepted
    };
    for w in offered {
        if accepted.contains(w)
            && let Some(kind) = DataRepresentationId::from_i16(*w)
        {
            return RepresentationNegotiation::Accepted(kind);
        }
    }
    RepresentationNegotiation::NoOverlap
}

/// Wire constraint matrix (§7.6.3.1.2, Table 60): for each DataRepresentation
/// and extensibility category, whether the pairing has an encapsulation
/// identifier. XCDR version 1 has one for APPENDABLE (and FINAL) as
/// `CDR_BE`/`CDR_LE` and for MUTABLE as `PL_CDR_BE`/`PL_CDR_LE`; version 2
/// has one for FINAL, APPENDABLE and MUTABLE.
///
/// Returns `Ok(())` if the combination is in the table; otherwise `Err`
/// with a description. No combination of the three representations is
/// outside it at present.
///
/// # Errors
/// `&'static str` with the violation.
pub fn check_data_repr_extensibility(
    repr: DataRepresentationId,
    ext: ExtensibilityForRepr,
) -> Result<(), &'static str> {
    use DataRepresentationId::*;
    use ExtensibilityForRepr::*;
    match (repr, ext) {
        (Xcdr1 | Xcdr2, Final | Appendable | Mutable) => Ok(()),
        // XML has its own representation, no direct extensibility
        // constraint in the same sense.
        (Xml, _) => Ok(()),
    }
}

/// Extensibility category for the DataRepresentation constraint matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensibilityForRepr {
    /// `@final`.
    Final,
    /// `@appendable`.
    Appendable,
    /// `@mutable`.
    Mutable,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {

    /// XTypes 1.3 §7.6.3.1: "The default value of the
    /// `DataRepresentationQosPolicy` shall be an empty list of
    /// preferences. An empty list of preferences shall be taken to be
    /// equivalent to a list containing the single element XCDR."
    ///
    /// Both directions and the pair of defaults. This used to answer
    /// `NoOverlap` for all three, which means two endpoints that touch
    /// neither policy do not match through this function.
    #[test]
    fn xtypes_7_6_3_1_1_an_empty_list_of_preferences_is_the_single_element_xcdr() {
        let xcdr = DataRepresentationId::Xcdr1 as i16;
        assert_eq!(
            negotiate_representation(&[], &[xcdr]),
            RepresentationNegotiation::Accepted(DataRepresentationId::Xcdr1)
        );
        assert_eq!(
            negotiate_representation(&[xcdr], &[]),
            RepresentationNegotiation::Accepted(DataRepresentationId::Xcdr1)
        );
        assert_eq!(
            negotiate_representation(&[], &[]),
            RepresentationNegotiation::Accepted(DataRepresentationId::Xcdr1)
        );
        // And the substitution is XCDR, not "anything": an empty offer
        // against a reader that takes only XCDR2 still finds nothing.
        assert_eq!(
            negotiate_representation(&[], &[DataRepresentationId::Xcdr2 as i16]),
            RepresentationNegotiation::NoOverlap
        );
    }
    use super::*;

    /// DDS-XTypes 1.3 §7.6.3.4.3: `TypeConsistencyEnforcementQosPolicy` is
    /// the `TypeConsistencyKind` (`@bit_bound(16)`, two octets) and five
    /// `boolean`s in declaration order — `ignore_sequence_bounds`,
    /// `ignore_string_bounds`, `ignore_member_names`,
    /// `prevent_type_widening`, `force_type_validation` — padded to eight
    /// octets, the body the vendors' default below has.
    #[test]
    fn xtypes_7_6_3_4_3_the_flags_sit_in_declaration_order() {
        let c = TypeConsistencyEnforcement {
            kind: TypeConsistencyKind::AllowTypeCoercion,
            ignore_sequence_bounds: false,
            ignore_string_bounds: false,
            ignore_member_names: true,
            prevent_type_widening: true,
            force_type_validation: true,
        };
        let octets = [0x01, 0x00, 0x00, 0x00, 0x01, 0x01, 0x01, 0x00];
        assert_eq!(c.to_bytes_le(), octets);
        assert_eq!(TypeConsistencyEnforcement::from_bytes_le(&octets), c);
    }

    /// The octets two vendors actually write. RTI Connext 7.7.0 and
    /// Fast DDS both announce PID_TYPE_CONSISTENCY_ENFORCEMENT with a
    /// body of eight and this content —
    /// `crates/discovery/tests/fixtures/vendor-discovery/{rti,fastdds}.frames`.
    #[test]
    fn xtypes_7_6_3_4_1_the_default_policy_is_the_octets_rti_and_fastdds_write() {
        assert_eq!(
            TypeConsistencyEnforcement::default().to_bytes_le(),
            alloc::vec![0x01, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00],
        );
        assert_eq!(
            TypeConsistencyEnforcement::from_bytes_le(&[
                0x01, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00
            ]),
            TypeConsistencyEnforcement::default(),
        );
    }

    /// The same policy in a big-endian parameter list: the kind's two
    /// octets swap, the booleans do not.
    #[test]
    fn xtypes_7_6_3_4_3_a_big_endian_body_swaps_the_kind_only() {
        let c = TypeConsistencyEnforcement {
            kind: TypeConsistencyKind::AllowTypeCoercion,
            ignore_sequence_bounds: false,
            ignore_string_bounds: true,
            ignore_member_names: true,
            prevent_type_widening: false,
            force_type_validation: true,
        };
        let octets = [0x00, 0x01, 0x00, 0x01, 0x01, 0x00, 0x01, 0x00];
        assert_eq!(c.to_bytes(false), octets);
        assert_eq!(TypeConsistencyEnforcement::from_bytes(&octets, false), c);
    }

    #[test]
    fn xtypes_7_4_negotiate_xcdr2_preferred() {
        let result = negotiate_representation(&[2, 0], &[0, 2]);
        assert_eq!(
            result,
            RepresentationNegotiation::Accepted(DataRepresentationId::Xcdr2)
        );
    }

    #[test]
    fn negotiate_fallback_to_xcdr1() {
        let result = negotiate_representation(&[0], &[0, 2]);
        assert_eq!(
            result,
            RepresentationNegotiation::Accepted(DataRepresentationId::Xcdr1)
        );
    }

    #[test]
    fn negotiate_no_overlap() {
        let result = negotiate_representation(&[2], &[0]);
        assert_eq!(result, RepresentationNegotiation::NoOverlap);
    }

    // ---- §7.6.3.1.2 Table 60 DataRepresentation/Extensibility-Matrix ----

    #[test]
    fn xcdr1_final_combination_is_allowed() {
        assert!(
            check_data_repr_extensibility(DataRepresentationId::Xcdr1, ExtensibilityForRepr::Final)
                .is_ok()
        );
    }

    #[test]
    fn xcdr1_mutable_combination_is_allowed() {
        // XCDR1 + Mutable via PL_CDR1.
        assert!(
            check_data_repr_extensibility(
                DataRepresentationId::Xcdr1,
                ExtensibilityForRepr::Mutable
            )
            .is_ok()
        );
    }

    /// Table 60 lists XCDR version 1 with APPENDABLE (`CDR_BE`, `CDR_LE`).
    #[test]
    fn xcdr1_appendable_is_allowed() {
        let res = check_data_repr_extensibility(
            DataRepresentationId::Xcdr1,
            ExtensibilityForRepr::Appendable,
        );
        assert!(res.is_ok());
    }

    #[test]
    fn xcdr2_supports_all_three_extensibilities() {
        for ext in [
            ExtensibilityForRepr::Final,
            ExtensibilityForRepr::Appendable,
            ExtensibilityForRepr::Mutable,
        ] {
            assert!(
                check_data_repr_extensibility(DataRepresentationId::Xcdr2, ext).is_ok(),
                "XCDR2 + {ext:?} must be allowed"
            );
        }
    }

    /// Annex D: `TypeConsistencyKind` has the two values
    /// `DISALLOW_TYPE_COERCION` and `ALLOW_TYPE_COERCION`. A third value
    /// on the wire is refused and not mapped to one of them.
    #[test]
    fn xtypes_7_6_3_4_1_type_consistency_kind_has_the_two_values_of_annex_d() {
        assert_eq!(
            TypeConsistencyKind::from_u32(0),
            Ok(TypeConsistencyKind::DisallowTypeCoercion)
        );
        assert_eq!(
            TypeConsistencyKind::from_u32(1),
            Ok(TypeConsistencyKind::AllowTypeCoercion)
        );
        assert_eq!(
            TypeConsistencyKind::from_u32(2),
            Err(UnknownTypeConsistencyKind(2))
        );
        let body = [0x02, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            TypeConsistencyEnforcement::try_from_bytes(&body, true),
            Err(UnknownTypeConsistencyKind(2))
        );
        // The lenient decoder reads 2 as OpenDDS before 3.35 numbers it,
        // ALLOW, with the booleans the parameter carries; any other value
        // as the stricter.
        let read = TypeConsistencyEnforcement::from_bytes(&body, true);
        assert_eq!(read.kind, TypeConsistencyKind::AllowTypeCoercion);
        assert!(read.ignore_sequence_bounds && read.ignore_string_bounds);
        let opendds = [0x02, 0x00, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00];
        let read = TypeConsistencyEnforcement::from_bytes(&opendds, true);
        assert_eq!(read.kind, TypeConsistencyKind::AllowTypeCoercion);
        assert!(read.ignore_member_names);
        assert!(!read.prevent_type_widening);
        let seven = [0x07, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00];
        let read = TypeConsistencyEnforcement::from_bytes(&seven, true);
        assert_eq!(read.kind, TypeConsistencyKind::DisallowTypeCoercion);
        assert!(read.ignore_sequence_bounds && read.ignore_string_bounds);
    }

    /// OpenDDS before 3.35 numbers `DISALLOW_TYPE_COERCION` 1 and
    /// `ALLOW_TYPE_COERCION` 2 (`dds/DdsDcpsCore.idl` of 3.34.0). Read
    /// under that numbering, 1 is DISALLOW — under Annex D's it is ALLOW —
    /// and 2 is ALLOW; 0, which OpenDDS's legacy decoder leaves as it is,
    /// and any other value read as DISALLOW.
    #[test]
    fn opendds_legacy_numbering_reads_one_as_disallow_and_two_as_allow() {
        let legacy = TypeConsistencyKindEncoding::OpenDdsLegacy;
        let body = |kind: u8| [kind, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00];
        let read = |kind: u8, encoding| {
            TypeConsistencyEnforcement::from_bytes_in(&body(kind), true, encoding).kind
        };
        assert_eq!(read(1, legacy), TypeConsistencyKind::DisallowTypeCoercion);
        assert_eq!(read(2, legacy), TypeConsistencyKind::AllowTypeCoercion);
        assert_eq!(read(0, legacy), TypeConsistencyKind::DisallowTypeCoercion);
        assert_eq!(read(3, legacy), TypeConsistencyKind::DisallowTypeCoercion);
        let spec = TypeConsistencyKindEncoding::Specification;
        assert_eq!(read(0, spec), TypeConsistencyKind::DisallowTypeCoercion);
        assert_eq!(read(1, spec), TypeConsistencyKind::AllowTypeCoercion);
        assert_eq!(read(2, spec), TypeConsistencyKind::AllowTypeCoercion);
        // The booleans do not depend on the numbering.
        let flags = TypeConsistencyEnforcement::from_bytes_in(&body(1), true, legacy);
        assert!(flags.ignore_sequence_bounds && flags.ignore_string_bounds);
        assert!(!flags.ignore_member_names && !flags.prevent_type_widening);
        // Big-endian: the kind's two octets swap.
        let be = [0x00, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            TypeConsistencyEnforcement::from_bytes_in(&be, false, legacy).kind,
            TypeConsistencyKind::DisallowTypeCoercion
        );
    }

    /// Written under the OpenDDS legacy numbering the kind is one more
    /// than Annex D's, in either byte order; the booleans are the same.
    #[test]
    fn opendds_legacy_numbering_writes_the_kind_plus_one() {
        let legacy = TypeConsistencyKindEncoding::OpenDdsLegacy;
        let allow = TypeConsistencyEnforcement::default();
        assert_eq!(
            allow.to_bytes_in(true, legacy),
            alloc::vec![0x02, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00]
        );
        let disallow = TypeConsistencyEnforcement::not_announced();
        assert_eq!(
            disallow.to_bytes_in(true, legacy),
            alloc::vec![0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00]
        );
        assert_eq!(disallow.to_bytes_in(false, legacy)[..2], [0x00, 0x01]);
        for policy in [allow, disallow] {
            assert_eq!(
                TypeConsistencyEnforcement::from_bytes_in(
                    &policy.to_bytes_in(true, legacy),
                    true,
                    legacy
                ),
                policy
            );
            assert_eq!(
                policy.to_bytes_in(true, TypeConsistencyKindEncoding::Specification),
                policy.to_bytes_le()
            );
        }
    }

    /// The setting's two spellings, and nothing else.
    #[test]
    fn type_consistency_kind_encoding_spellings() {
        for encoding in [
            TypeConsistencyKindEncoding::Specification,
            TypeConsistencyKindEncoding::OpenDdsLegacy,
        ] {
            assert_eq!(
                TypeConsistencyKindEncoding::parse(encoding.as_str()),
                Some(encoding)
            );
        }
        assert_eq!(
            TypeConsistencyKindEncoding::default(),
            TypeConsistencyKindEncoding::Specification
        );
        assert_eq!(TypeConsistencyKindEncoding::parse("opendds"), None);
    }

    /// DDS-XTypes 1.4 Beta 1 §7.6.3.4.1 adds `ignore_literal_names`,
    /// `ignore_units`, `ignore_unspecified_units`, `ignore_ranges` and
    /// `use_xtypes_1_3_union_assignability` to the `@appendable` policy:
    /// a body of twelve octets. The seven this type has members for are
    /// read, the five after them are left, and the reading does not fail.
    #[test]
    fn xtypes_1_4_beta_1_a_twelve_octet_policy_reads_its_first_seven() {
        let body = [
            0x00, 0x00, // kind: DISALLOW_TYPE_COERCION
            0x01, 0x00, 0x01, 0x01, 0x00, // the five booleans of 1.3
            0x01, 0x01, 0x01, 0x01, 0x01, // the five booleans of 1.4 Beta 1
        ];
        let expected = TypeConsistencyEnforcement {
            kind: TypeConsistencyKind::DisallowTypeCoercion,
            ignore_sequence_bounds: true,
            ignore_string_bounds: false,
            ignore_member_names: true,
            prevent_type_widening: true,
            force_type_validation: false,
        };
        assert_eq!(TypeConsistencyEnforcement::from_bytes_le(&body), expected);
        assert_eq!(
            TypeConsistencyEnforcement::try_from_bytes(&body, true),
            Ok(expected)
        );
        assert_eq!(
            TypeConsistencyEnforcement::from_bytes_in(
                &body,
                true,
                TypeConsistencyKindEncoding::OpenDdsLegacy
            ),
            expected
        );
    }
}
