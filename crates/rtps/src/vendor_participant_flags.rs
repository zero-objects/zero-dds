// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! Vendor-specific participant flags of an SPDP announcement that decide
//! how this tree reads the `TypeConsistencyEnforcementQosPolicy` (PID
//! 0x0074, DDS-XTypes 1.3 §7.6.3.4) of the participant's readers.
//!
//! Two vendors announce in their SPDP data how their readers treat the
//! policy, each in a parameter of its own vendor-specific range
//! (DDSI-RTPS 2.5 Table 9.6: "Vendor-specific ParameterId. Will not be
//! recognized by other vendors' implementations."). Each is read only
//! from a participant of that vendor:
//!
//! * OpenDDS (vendor 0x0103), `PID_OPENDDS_PARTICIPANT_FLAGS` (0xB005,
//!   `PID_OPENDDS_BASE + 5` with `PID_OPENDDS_BASE` = 0x8000 + 0x3000 in
//!   `dds/DCPS/RTPS/RtpsCore.idl`): `OpenDDSParticipantFlags_t`, one
//!   `unsigned long`. Bit `PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND` (0x10)
//!   says the participant numbers `TypeConsistencyKind` as Annex D does;
//!   an OpenDDS participant without it numbers it as OpenDDS before 3.35
//!   did (`Spdp::participant_uses_xtypes_type_consistency_kind_i`).
//! * Eclipse Cyclone DDS (vendor 0x0110), `PID_ADLINK_PARTICIPANT_VERSION_INFO`
//!   (0x8007, `ddsi__protocol.h`): `uint32 version`, `uint32 flags`,
//!   `uint32 unused[3]` and a string (`ddsi_plist.c`, `Xux5`). Bit
//!   `DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW` (1 << 6) of `flags` says the
//!   participant reads a reader without PID 0x0074 as DISALLOW (Cyclone DDS
//!   pull request #2517, `ddsi_discovery_endpoint.c`); a Cyclone participant
//!   without it reads such a reader as ALLOW and announces none for a
//!   reader at the default policy.
//!
//! Neither parameter is written by this tree: each means something only
//! under its own vendor id.

use crate::parameter_list::ParameterList;
use crate::participant_data::ENCAPSULATION_PL_CDR_LE;
use crate::wire_types::VendorId;
use zerodds_types::qos::{TypeConsistencyKind, TypeConsistencyKindEncoding};

/// `PID_OPENDDS_PARTICIPANT_FLAGS`: OpenDDS's vendor-specific SPDP
/// parameter with the participant flags (`dds/DCPS/RTPS/RtpsCore.idl`).
pub const PID_OPENDDS_PARTICIPANT_FLAGS: u16 = 0xB005;

/// `PID_ADLINK_PARTICIPANT_VERSION_INFO`: the vendor-specific SPDP
/// parameter of Cyclone DDS with version information and flags
/// (`ddsi__protocol.h`).
pub const PID_ADLINK_PARTICIPANT_VERSION_INFO: u16 = 0x8007;

/// `PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND` of `OpenDDSParticipantFlags_t`:
/// the participant numbers `TypeConsistencyKind` as Annex D does.
pub const OPENDDS_XTYPES_TYPE_CONSISTENCY_KIND: u32 = 0x10;

/// `DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW` of the `flags` of
/// `PID_ADLINK_PARTICIPANT_VERSION_INFO`: the participant reads a reader
/// that announces no PID 0x0074 as DISALLOW_TYPE_COERCION.
pub const CYCLONE_DISCOVERY_TCE_DISALLOW: u32 = 1 << 6;

/// The flags a participant announced in the vendor-specific SPDP
/// parameters of the module documentation. `None`: the participant is not
/// of that vendor, or announced no such parameter, or one too short to
/// hold the flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct VendorParticipantFlags {
    /// `OpenDDSParticipantFlags_t::bits` of `PID_OPENDDS_PARTICIPANT_FLAGS`
    /// (0xB005) of an OpenDDS participant.
    pub opendds: Option<u32>,
    /// `flags` of `PID_ADLINK_PARTICIPANT_VERSION_INFO` (0x8007) of an
    /// Eclipse Cyclone DDS participant.
    pub eclipse: Option<u32>,
}

impl VendorParticipantFlags {
    /// Reads the flags off the parameter list of an SPDP announcement of a
    /// participant of `vendor`. A parameter of another vendor's range is
    /// not read.
    #[must_use]
    pub fn from_parameter_list(pl: &ParameterList, little_endian: bool, vendor: VendorId) -> Self {
        let word = |id: u16, offset: usize| -> Option<u32> {
            let value = pl.find(id)?.value.as_slice();
            let octets: [u8; 4] = value.get(offset..offset + 4)?.try_into().ok()?;
            Some(if little_endian {
                u32::from_le_bytes(octets)
            } else {
                u32::from_be_bytes(octets)
            })
        };
        Self {
            opendds: (vendor == VendorId::OPENDDS)
                .then(|| word(PID_OPENDDS_PARTICIPANT_FLAGS, 0))
                .flatten(),
            // `flags` follows `version`.
            eclipse: (vendor == VendorId::CYCLONE)
                .then(|| word(PID_ADLINK_PARTICIPANT_VERSION_INFO, 4))
                .flatten(),
        }
    }

    /// Reads the flags off a serialized SPDP announcement (a PL_CDR
    /// encapsulation header and the parameter list). One that does not
    /// decode carries no flags.
    #[must_use]
    pub fn from_pl_cdr(bytes: &[u8], vendor: VendorId) -> Self {
        if vendor != VendorId::OPENDDS && vendor != VendorId::CYCLONE {
            return Self::default();
        }
        let little_endian = match bytes.get(..2) {
            Some(b) if b == ENCAPSULATION_PL_CDR_LE => true,
            Some([0x00, 0x02]) => false,
            _ => return Self::default(),
        };
        bytes
            .get(4..)
            .and_then(|body| ParameterList::from_bytes(body, little_endian).ok())
            .map_or_else(Self::default, |pl| {
                Self::from_parameter_list(&pl, little_endian, vendor)
            })
    }

    /// How the readers of a participant of `vendor` with these flags number
    /// `TypeConsistencyKind` in PID 0x0074: OpenDDS without
    /// [`OPENDDS_XTYPES_TYPE_CONSISTENCY_KIND`] (OpenDDS before 3.35, or
    /// 3.35 and later with `UseLegacyTypeConsistencyKind`) as OpenDDS
    /// before 3.35 did, every other participant as Annex D does — as
    /// OpenDDS itself reads a participant of another vendor.
    #[must_use]
    pub fn type_consistency_kind_encoding(&self, vendor: VendorId) -> TypeConsistencyKindEncoding {
        if vendor == VendorId::OPENDDS
            && self
                .opendds
                .is_none_or(|bits| bits & OPENDDS_XTYPES_TYPE_CONSISTENCY_KIND == 0)
        {
            TypeConsistencyKindEncoding::OpenDdsLegacy
        } else {
            TypeConsistencyKindEncoding::Specification
        }
    }

    /// The kind a reader of a participant of `vendor` with these flags
    /// requests when its announcement carries no PID 0x0074.
    ///
    /// DDS-XTypes 1.3 §7.6.3.4.1: the Service "shall assume a kind of
    /// DISALLOW_TYPE_COERCION" for such a reader; footnote 8 asks that both
    /// sides reach the same conclusion. Two vendors do not write the PID
    /// for a reader at the default policy, ALLOW_TYPE_COERCION, and read
    /// its absence as that default:
    ///
    /// * OpenDDS (3.34.0 and the master branch: `ParameterListConverter.cpp`
    ///   writes the policy only when it is not the default and starts a
    ///   received reader from the default);
    /// * Cyclone DDS without [`CYCLONE_DISCOVERY_TCE_DISALLOW`] (11.1.0 and
    ///   before: `ddsi_default_qos_reader` merged into the received QoS),
    ///   including one that sends no `PID_ADLINK_PARTICIPANT_VERSION_INFO`.
    ///
    /// For them it is ALLOW_TYPE_COERCION; for Cyclone DDS with the flag
    /// and every other vendor (Fast DDS and RTI Connext write the PID for
    /// every reader) it is the clause's DISALLOW_TYPE_COERCION.
    #[must_use]
    pub fn absent_type_consistency_kind(&self, vendor: VendorId) -> TypeConsistencyKind {
        let cyclone_allows = vendor == VendorId::CYCLONE
            && self
                .eclipse
                .is_none_or(|flags| flags & CYCLONE_DISCOVERY_TCE_DISALLOW == 0);
        if vendor == VendorId::OPENDDS || cyclone_allows {
            TypeConsistencyKind::AllowTypeCoercion
        } else {
            TypeConsistencyKind::DisallowTypeCoercion
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::parameter_list::Parameter;
    use alloc::vec::Vec;

    fn announcement(params: &[(u16, Vec<u8>)], little_endian: bool) -> Vec<u8> {
        let mut pl = ParameterList::new();
        for (id, value) in params {
            pl.push(Parameter::new(*id, value.clone()));
        }
        let mut out = if little_endian {
            alloc::vec![0x00, 0x03, 0x00, 0x00]
        } else {
            alloc::vec![0x00, 0x02, 0x00, 0x00]
        };
        out.extend_from_slice(&pl.to_bytes(little_endian));
        out
    }

    /// Cyclone's `PID_ADLINK_PARTICIPANT_VERSION_INFO`: version, flags,
    /// three unused words and the `internals` string.
    fn version_info(flags: u32, little_endian: bool) -> Vec<u8> {
        let word = |w: u32| {
            if little_endian {
                w.to_le_bytes()
            } else {
                w.to_be_bytes()
            }
        };
        let mut v = Vec::new();
        for w in [0, flags, 0, 0, 0, 4] {
            v.extend_from_slice(&word(w));
        }
        v.extend_from_slice(b"a/b\0");
        v
    }

    /// The OpenDDS 3.34.0 SPDP announcement of
    /// `crates/discovery/tests/fixtures/vendor-discovery/opendds.frames`
    /// carries `PID_OPENDDS_PARTICIPANT_FLAGS` = 3
    /// (`PFLAGS_DIRECTED_HEARTBEAT | PFLAGS_NO_ASSOCIATED_WRITERS`), without
    /// the bit 0x10: its readers number the kind as OpenDDS before 3.35.
    #[test]
    fn an_opendds_participant_without_bit_0x10_numbers_the_kind_as_before_3_35() {
        let bytes = announcement(
            &[(PID_OPENDDS_PARTICIPANT_FLAGS, 3u32.to_le_bytes().to_vec())],
            true,
        );
        let flags = VendorParticipantFlags::from_pl_cdr(&bytes, VendorId::OPENDDS);
        assert_eq!(flags.opendds, Some(3));
        assert_eq!(flags.eclipse, None);
        assert_eq!(
            flags.type_consistency_kind_encoding(VendorId::OPENDDS),
            TypeConsistencyKindEncoding::OpenDdsLegacy
        );
        // No parameter at all: the same.
        assert_eq!(
            VendorParticipantFlags::default().type_consistency_kind_encoding(VendorId::OPENDDS),
            TypeConsistencyKindEncoding::OpenDdsLegacy
        );
    }

    /// OpenDDS 3.35 sets `PFLAGS_XTYPES_TYPE_CONSISTENCY_KIND` unless
    /// `UseLegacyTypeConsistencyKind` is set: Annex D's numbering.
    #[test]
    fn an_opendds_participant_with_bit_0x10_numbers_the_kind_as_annex_d() {
        for little_endian in [true, false] {
            let bits: u32 = 0x13;
            let value = if little_endian {
                bits.to_le_bytes()
            } else {
                bits.to_be_bytes()
            };
            let bytes = announcement(
                &[(PID_OPENDDS_PARTICIPANT_FLAGS, value.to_vec())],
                little_endian,
            );
            let flags = VendorParticipantFlags::from_pl_cdr(&bytes, VendorId::OPENDDS);
            assert_eq!(flags.opendds, Some(0x13));
            assert_eq!(
                flags.type_consistency_kind_encoding(VendorId::OPENDDS),
                TypeConsistencyKindEncoding::Specification
            );
        }
    }

    /// 0xB005 and 0x8007 are vendor-specific: under another vendor id they
    /// are not read, and that vendor's readers number the kind as Annex D.
    #[test]
    fn a_vendor_parameter_is_read_only_under_its_own_vendor_id() {
        let bytes = announcement(
            &[
                (PID_OPENDDS_PARTICIPANT_FLAGS, 0u32.to_le_bytes().to_vec()),
                (
                    PID_ADLINK_PARTICIPANT_VERSION_INFO,
                    version_info(CYCLONE_DISCOVERY_TCE_DISALLOW, true),
                ),
            ],
            true,
        );
        for vendor in [VendorId::FASTDDS, VendorId::RTI_CONNEXT, VendorId::ZERODDS] {
            let flags = VendorParticipantFlags::from_pl_cdr(&bytes, vendor);
            assert_eq!(flags, VendorParticipantFlags::default());
            assert_eq!(
                flags.type_consistency_kind_encoding(vendor),
                TypeConsistencyKindEncoding::Specification
            );
        }
        assert_eq!(
            VendorParticipantFlags::from_pl_cdr(&bytes, VendorId::OPENDDS),
            VendorParticipantFlags {
                opendds: Some(0),
                eclipse: None
            }
        );
        assert_eq!(
            VendorParticipantFlags::from_pl_cdr(&bytes, VendorId::CYCLONE),
            VendorParticipantFlags {
                opendds: None,
                eclipse: Some(CYCLONE_DISCOVERY_TCE_DISALLOW)
            }
        );
    }

    /// The reading of a reader without PID 0x0074, per vendor
    /// (XTypes 1.3 §7.6.3.4.1 and the module documentation).
    #[test]
    fn xtypes_7_6_3_4_1_an_absent_policy_per_vendor() {
        let allow = TypeConsistencyKind::AllowTypeCoercion;
        let disallow = TypeConsistencyKind::DisallowTypeCoercion;
        let none = VendorParticipantFlags::default();
        // OpenDDS: ALLOW, whatever its flags.
        assert_eq!(none.absent_type_consistency_kind(VendorId::OPENDDS), allow);
        let opendds = VendorParticipantFlags {
            opendds: Some(0x13),
            eclipse: None,
        };
        assert_eq!(
            opendds.absent_type_consistency_kind(VendorId::OPENDDS),
            allow
        );
        // Cyclone without the flag, or without the parameter: ALLOW.
        assert_eq!(none.absent_type_consistency_kind(VendorId::CYCLONE), allow);
        let cyclone_11 = VendorParticipantFlags {
            opendds: None,
            eclipse: Some(0),
        };
        assert_eq!(
            cyclone_11.absent_type_consistency_kind(VendorId::CYCLONE),
            allow
        );
        // Cyclone with DDSI_CYCLONE_FL_DISCOVERY_TCE_DISALLOW: the clause.
        let cyclone_2517 = VendorParticipantFlags {
            opendds: None,
            eclipse: Some(CYCLONE_DISCOVERY_TCE_DISALLOW),
        };
        assert_eq!(
            cyclone_2517.absent_type_consistency_kind(VendorId::CYCLONE),
            disallow
        );
        // Every other vendor: the clause.
        for vendor in [
            VendorId::FASTDDS,
            VendorId::RTI_CONNEXT,
            VendorId::ZERODDS,
            VendorId::INTERCOM,
            VendorId::DUST,
            VendorId::UNKNOWN,
        ] {
            assert_eq!(none.absent_type_consistency_kind(vendor), disallow);
            // Cyclone's flags word under another vendor id decides nothing.
            assert_eq!(cyclone_11.absent_type_consistency_kind(vendor), disallow);
        }
    }

    /// The `flags` word is the second of `PID_ADLINK_PARTICIPANT_VERSION_INFO`,
    /// in the byte order of the parameter list; a value too short for it
    /// carries no flags.
    #[test]
    fn the_cyclone_flags_are_the_second_word_of_the_version_info() {
        for little_endian in [true, false] {
            let bytes = announcement(
                &[(
                    PID_ADLINK_PARTICIPANT_VERSION_INFO,
                    version_info(CYCLONE_DISCOVERY_TCE_DISALLOW | 1, little_endian),
                )],
                little_endian,
            );
            assert_eq!(
                VendorParticipantFlags::from_pl_cdr(&bytes, VendorId::CYCLONE).eclipse,
                Some(CYCLONE_DISCOVERY_TCE_DISALLOW | 1)
            );
        }
        let short = announcement(
            &[(PID_ADLINK_PARTICIPANT_VERSION_INFO, alloc::vec![0; 4])],
            true,
        );
        assert_eq!(
            VendorParticipantFlags::from_pl_cdr(&short, VendorId::CYCLONE).eclipse,
            None
        );
        // Not a parameter list at all.
        assert_eq!(
            VendorParticipantFlags::from_pl_cdr(&[0x00, 0x01, 0, 0], VendorId::CYCLONE),
            VendorParticipantFlags::default()
        );
    }
}
