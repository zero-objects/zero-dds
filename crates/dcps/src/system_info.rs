// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The host, program and process id a participant announces in its SPDP
//! data (`discovery.participant_system_info`, GitHub #91).
//!
//! No OMG specification names a property for the host or the process of a
//! participant. DDS-Security 1.2 §7.3.21 and §7.5.1.4 carry the entries of
//! the participant's `PropertyQosPolicy` with `propagate = TRUE` in the
//! `PID_PROPERTY_LIST` of its `ParticipantBuiltinTopicData`; the names are
//! the vendor's. These are the names of Cyclone DDS
//! (`ddsi_protocol.h`: `__Hostname`, `__ProcessName`, `__Pid`), which
//! Cyclone DDS Insight reads first and `cyclonedds ps` reads alone. They do
//! not start with `org.zerodds.`, the prefix ZeroDDS gives every other name
//! of its own (DDS-Security 1.2 §7.3.2): a name under that prefix would be
//! read by no tool (`docs/spec-coverage/dds-security-1.2.md`, §7.3.2).
//!
//! - `__Hostname`: [`crate::participant::host_name`]; without a host name
//!   the entry is left out, as Cyclone DDS leaves it out.
//! - `__ProcessName`: the file name of the program without its directory
//!   ([`process_name`]).
//! - `__Pid`: the process id in decimal, as the process sees it in its own
//!   PID namespace ([`std::process::id`]), not the masked value of the GUID
//!   prefix.
//!
//! No user name, no path, no network addresses: Cyclone DDS fills
//! `__NetworkAddresses` on the receiving side from the locators it
//! receives and does not send it.
//!
//! A participant created through
//! [`crate::factory::DomainParticipantFactory`] takes the entries into its
//! `PropertyQosPolicy` when it is created and at each `set_qos`, for each
//! name the application's QoS does not carry ([`add_unset`], as Cyclone DDS
//! `ddsi_participant.c` takes its defaults); an entry of the application
//! wins, `propagate = FALSE` included, which keeps the name off the wire. A
//! [`crate::runtime::DcpsRuntime`] started without a `DomainParticipant`
//! (the C API's runtime, the bridges) adds them to its SPDP data itself
//! ([`add_unset_wire`]).
//!
//! The values go out in every SPDP announcement, to every participant of
//! the domain and by multicast. Without the RTPS pre-shared key of
//! DDS-Security 1.2 §9.4.2.4 (`is_rtps_psk_protected`) the SPDP message on
//! `DCPSParticipants` is not protected, with `discovery_protection_kind`
//! ENCRYPT too (§7.5.7: it is an RTPS Bootstrapping Message): the values
//! stand in it as plain text.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use std::ffi::OsStr;
use std::path::Path;

use zerodds_qos::PropertyQosPolicy;
use zerodds_rtps::property_list::{WireProperty, WirePropertyList};

/// The name of the host (`ddsi_protocol.h`
/// `DDS_BUILTIN_TOPIC_PARTICIPANT_PROPERTY_HOSTNAME`).
pub const HOSTNAME: &str = "__Hostname";

/// The file name of the program (`ddsi_protocol.h`
/// `DDS_BUILTIN_TOPIC_PARTICIPANT_PROPERTY_PROCESS_NAME`).
pub const PROCESS_NAME: &str = "__ProcessName";

/// The process id in decimal (`ddsi_protocol.h`
/// `DDS_BUILTIN_TOPIC_PARTICIPANT_PROPERTY_PID`).
pub const PID: &str = "__Pid";

/// The entries of this process, `(name, value)`: [`HOSTNAME`] where the
/// host has a name, [`PROCESS_NAME`], [`PID`]. Read at each call.
#[must_use]
pub fn entries() -> Vec<(&'static str, String)> {
    let mut out = Vec::with_capacity(3);
    if let Some(host) = crate::participant::host_name() {
        out.push((HOSTNAME, host));
    }
    out.push((PROCESS_NAME, process_name()));
    out.push((PID, alloc::format!("{}", std::process::id())));
    out
}

/// The file name of the program without its directory: from
/// [`std::env::current_exe`], else from the first argument of the command
/// line, else `process-<pid>` (the fallback of Cyclone DDS
/// `ddsrt_getprocessname`).
#[must_use]
pub fn process_name() -> String {
    process_name_from(
        std::env::current_exe().ok().as_deref(),
        std::env::args_os().next().as_deref(),
        std::process::id(),
    )
}

/// [`process_name`] over its three sources. A name that is not UTF-8 or
/// empty does not count.
#[must_use]
pub fn process_name_from(exe: Option<&Path>, argv0: Option<&OsStr>, pid: u32) -> String {
    let file_name = |path: &Path| {
        path.file_name()
            .and_then(OsStr::to_str)
            .filter(|name| !name.is_empty())
            .map(String::from)
    };
    exe.and_then(file_name)
        .or_else(|| argv0.map(Path::new).and_then(file_name))
        .unwrap_or_else(|| alloc::format!("process-{pid}"))
}

/// Adds [`entries`] with `propagate = TRUE` to `property`, each whose name
/// `property` does not carry; an entry `property` carries stays as it is,
/// with its value and its `propagate`.
pub fn add_unset(property: &mut PropertyQosPolicy) {
    for (name, value) in entries() {
        if property.get(name).is_none() {
            property.set_propagated(name, value, true);
        }
    }
}

/// Adds [`entries`] to the wire form of a `PID_PROPERTY_LIST`, each whose
/// name `list` does not carry.
pub fn add_unset_wire(list: &mut WirePropertyList) {
    for (name, value) in entries() {
        if list.get(name).is_none() {
            list.push(WireProperty::new(name, value));
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;

    /// The three names are Cyclone DDS's (`ddsi_protocol.h`), the names
    /// Cyclone DDS Insight and `cyclonedds ps` read; they are the
    /// documented exception to the prefix `org.zerodds.` (DDS-Security 1.2
    /// §7.3.2).
    #[test]
    fn security_7_3_2_the_system_information_carries_the_names_of_cyclone_dds() {
        assert_eq!(
            (HOSTNAME, PROCESS_NAME, PID),
            ("__Hostname", "__ProcessName", "__Pid")
        );
        let names: Vec<&str> = entries().iter().map(|(name, _)| *name).collect();
        for name in &names {
            assert!(!name.starts_with("dds.sec."), "{name} is reserved");
        }
        assert!(names.ends_with(&[PROCESS_NAME, PID]), "{names:?}");
    }

    /// The values: the host name of this host, the program's file name
    /// without a directory, the process id in decimal.
    #[test]
    fn the_entries_are_the_host_the_program_and_the_process_id() {
        let entries = entries();
        let value = |name: &str| {
            entries
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| v.clone())
        };
        assert_eq!(value(HOSTNAME), crate::participant::host_name());
        assert_eq!(value(PID), Some(std::process::id().to_string()));
        let program = value(PROCESS_NAME).expect("a program name");
        assert!(!program.is_empty());
        assert!(
            !program.contains('/') && !program.contains('\\'),
            "{program}"
        );
        assert_eq!(program, process_name());
        let exe = std::env::current_exe().expect("the test binary");
        assert_eq!(
            Some(program.as_str()),
            exe.file_name().and_then(OsStr::to_str)
        );
    }

    /// The program name falls back from the executable to the first
    /// argument to `process-<pid>`, and never carries a directory.
    #[test]
    fn the_program_name_has_no_directory_and_falls_back_to_process_pid() {
        assert_eq!(
            process_name_from(
                Some(Path::new("/home/someone/bin/robot")),
                Some(OsStr::new("./other")),
                7
            ),
            "robot"
        );
        assert_eq!(
            process_name_from(None, Some(OsStr::new("/usr/local/bin/talker")), 7),
            "talker"
        );
        assert_eq!(
            process_name_from(Some(Path::new("/")), Some(OsStr::new("")), 7),
            "process-7"
        );
        assert_eq!(process_name_from(None, None, 4242), "process-4242");
    }

    /// An entry the application set wins over the default, also with
    /// `propagate = FALSE`; the names it did not set are added with
    /// `propagate = TRUE`.
    #[test]
    fn security_7_3_21_add_unset_keeps_each_entry_the_policy_carries() {
        let mut property = PropertyQosPolicy::new()
            .with_propagated(PROCESS_NAME, "my-robot")
            .with(PID, "");
        add_unset(&mut property);
        let entry = |name: &str| {
            property
                .entries()
                .find(|(n, _, _)| *n == name)
                .map(|(_, v, p)| (v.to_string(), p))
        };
        assert_eq!(entry(PROCESS_NAME), Some(("my-robot".into(), true)));
        assert_eq!(entry(PID), Some((String::new(), false)));
        assert_eq!(
            entry(HOSTNAME),
            crate::participant::host_name().map(|h| (h, true))
        );
        let propagated: Vec<&str> = property.propagated().map(|(n, _)| n).collect();
        assert!(!propagated.contains(&PID), "{propagated:?}");

        let mut list = WirePropertyList::new().with(WireProperty::new(PROCESS_NAME, "my-robot"));
        add_unset_wire(&mut list);
        assert_eq!(list.get(PROCESS_NAME), Some("my-robot"));
        assert_eq!(list.get(PID), Some(std::process::id().to_string().as_str()));
        assert_eq!(
            list.get(HOSTNAME).map(String::from),
            crate::participant::host_name()
        );
    }
}
