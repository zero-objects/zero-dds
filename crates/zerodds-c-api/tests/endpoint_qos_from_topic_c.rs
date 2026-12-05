// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The `qos` argument of the C API's DataWriter and DataReader creation (DDS
//! 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5), with the rule `zerodds-dcps` has
//! (`EndpointQosArg::resolve`):
//!
//! - a QoS is taken as it is;
//! - NULL and `zerodds_datawriter_qos_default()` /
//!   `zerodds_datareader_qos_default()` (`*_QOS_DEFAULT`) are the default
//!   QoS the Publisher or Subscriber holds at the call; with the setting
//!   `dcps.endpoint_qos_from_topic` (env `ZERODDS_ENDPOINT_QOS_FROM_TOPIC`,
//!   GitHub #75) that default with the Topic QoS copied over it;
//! - `zerodds_datawriter_qos_use_topic_qos()` /
//!   `zerodds_datareader_qos_use_topic_qos()` (`*_QOS_USE_TOPIC_QOS`) are
//!   that default with the Topic QoS copied over it, always; for a reader
//!   on a ContentFilteredTopic the related Topic's.
//!
//! Before, NULL was the default alone and the C API had no
//! `*_QOS_USE_TOPIC_QOS`: a DEADLINE set on the topic did not reach a C
//! endpoint in any way but by copying it over by hand.
//!
//! The setting belongs to the runtime, which `zerodds_dpf_create_participant`
//! reads from the standard paths; the C API creates no participant from a
//! configuration it is given. The test of the setting therefore runs itself
//! as a child, once without `ZERODDS_ENDPOINT_QOS_FROM_TOPIC` and once with
//! each spelling of "on", so that no other test of this binary sees the
//! variable (as `crates/dcps-async/tests/spawn_in_tokio_settings.rs`). A file
//! of the standard paths overrides the environment; on a host whose system
//! configuration sets `dcps.endpoint_qos_from_topic` the child says so and
//! checks nothing.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stdout,
    missing_docs
)]

use std::ffi::CString;
use std::process::Command;
use std::ptr;

use zerodds::builtin_type_ffi::{
    ZERODDS_BUILTIN_STRING, zerodds_dp_create_builtin_topic, zerodds_pub_create_builtin_datawriter,
    zerodds_sub_create_builtin_datareader,
};
use zerodds::entities::{
    ZeroDdsDataReader, ZeroDdsDataWriter, ZeroDdsDomainParticipant, ZeroDdsPublisher,
    ZeroDdsSubscriber,
};
use zerodds::extra_ffi::{
    zerodds_dp_get_default_topic_qos, zerodds_dr_get_qos, zerodds_dr_set_qos, zerodds_dw_get_qos,
    zerodds_dw_set_qos, zerodds_pub_copy_from_topic_qos, zerodds_pub_get_default_datawriter_qos,
    zerodds_pub_set_default_datawriter_qos, zerodds_sub_copy_from_topic_qos,
    zerodds_sub_get_default_datareader_qos, zerodds_sub_set_default_datareader_qos,
};
use zerodds::factory_ffi::{
    zerodds_dpf_create_participant, zerodds_dpf_delete_participant, zerodds_dpf_get_instance,
};
use zerodds::participant_ffi::{
    zerodds_dp_create_contentfilteredtopic, zerodds_dp_create_publisher,
    zerodds_dp_create_subscriber, zerodds_dp_create_topic, zerodds_dp_delete_contained_entities,
};
use zerodds::publisher_ffi::zerodds_pub_create_datawriter;
use zerodds::qos_ffi::{
    ZeroDdsDataReaderQos, ZeroDdsDataRepresentationQosPolicy, ZeroDdsDataWriterQos,
    ZeroDdsDuration, ZeroDdsTopicQos, ZeroDdsUserDataQosPolicy, dr_qos_from_c, dw_qos_from_c,
    zerodds_datareader_qos_default, zerodds_datareader_qos_use_topic_qos,
    zerodds_datawriter_qos_default, zerodds_datawriter_qos_use_topic_qos,
};
use zerodds::subscriber_ffi::{
    zerodds_sub_create_datareader, zerodds_sub_create_datareader_with_cft,
};

const OK: i32 = 0;
const BAD_PARAMETER: i32 = -6;

/// The setting's environment variable.
const SETTING: &str = "ZERODDS_ENDPOINT_QOS_FROM_TOPIC";

/// Set in a child run: `1` when the child expects the setting on, `0` off.
const CHILD: &str = "ZERODDS_C_ENDPOINT_QOS_TEST_CHILD";

const SETTING_TEST: &str =
    "dcps_2_2_2_4_1_5_null_and_the_default_placeholder_follow_endpoint_qos_from_topic";

/// DEADLINE of the topic, as in GitHub #71.
const THREE_SECONDS: (i32, u32) = (3, 0);
/// LIFESPAN of the topic.
const FIVE_SECONDS: (i32, u32) = (5, 0);
/// `autopurge_disposed_samples_delay` of the subscriber's default reader QoS.
const NINE_SECONDS: (i32, u32) = (9, 0);
/// DURABILITY TRANSIENT_LOCAL in the C API.
const TRANSIENT_LOCAL: u32 = 1;

fn pair(d: ZeroDdsDuration) -> (i32, u32) {
    (d.sec, d.nanosec)
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

/// A participant of the factory, which reads its runtime settings from the
/// standard paths.
///
/// # Safety
/// Calls the C API; the caller deletes the participant.
unsafe fn participant(domain: i32) -> *mut ZeroDdsDomainParticipant {
    // SAFETY: the factory singleton; NULL QoS is the default.
    let dp = unsafe {
        zerodds_dpf_create_participant(zerodds_dpf_get_instance(), domain as u32, ptr::null())
    };
    assert!(!dp.is_null(), "participant");
    dp
}

/// Deletes `dp` with everything in it.
///
/// # Safety
/// `dp` is live and not used afterwards.
unsafe fn delete(dp: *mut ZeroDdsDomainParticipant) {
    // SAFETY: live per the contract.
    unsafe {
        assert_eq!(zerodds_dp_delete_contained_entities(dp), OK);
        assert_eq!(
            zerodds_dpf_delete_participant(zerodds_dpf_get_instance(), dp),
            OK
        );
    }
}

/// The participant's default Topic QoS with DEADLINE 3 s, LIFESPAN 5 s and
/// DURABILITY TRANSIENT_LOCAL: policies a writer and a reader both carry,
/// away from their defaults.
///
/// # Safety
/// `dp` is live.
unsafe fn topic_qos(dp: *mut ZeroDdsDomainParticipant) -> ZeroDdsTopicQos {
    // SAFETY: plain data; all-zero is no TOPIC_DATA buffer, which the
    // default topic QoS does not need.
    let mut qos: ZeroDdsTopicQos = unsafe { core::mem::zeroed() };
    // SAFETY: `dp` is live; `qos` is writable.
    assert_eq!(
        unsafe { zerodds_dp_get_default_topic_qos(dp, &mut qos) },
        OK
    );
    qos.deadline.period = ZeroDdsDuration { sec: 3, nanosec: 0 };
    qos.lifespan.duration = ZeroDdsDuration { sec: 5, nanosec: 0 };
    qos.durability.kind = TRANSIENT_LOCAL;
    qos
}

/// A publisher whose default DataWriter QoS has OWNERSHIP_STRENGTH 7, a
/// policy a Topic does not carry, and that default.
///
/// # Safety
/// `dp` is live.
unsafe fn publisher(
    dp: *mut ZeroDdsDomainParticipant,
) -> (*mut ZeroDdsPublisher, ZeroDdsDataWriterQos) {
    // SAFETY: `dp` is live; the QoS structs are plain data written by the calls.
    unsafe {
        let p = zerodds_dp_create_publisher(dp, ptr::null());
        assert!(!p.is_null(), "publisher");
        let mut qos: ZeroDdsDataWriterQos = core::mem::zeroed();
        assert_eq!(zerodds_pub_get_default_datawriter_qos(p, &mut qos), OK);
        qos.ownership_strength.value = 7;
        assert_eq!(zerodds_pub_set_default_datawriter_qos(p, &qos), OK);
        let mut default: ZeroDdsDataWriterQos = core::mem::zeroed();
        assert_eq!(zerodds_pub_get_default_datawriter_qos(p, &mut default), OK);
        assert_eq!(default.ownership_strength.value, 7);
        (p, default)
    }
}

/// A subscriber whose default DataReader QoS has
/// `autopurge_disposed_samples_delay` 9 s, a policy a Topic does not carry,
/// and that default.
///
/// # Safety
/// `dp` is live.
unsafe fn subscriber(
    dp: *mut ZeroDdsDomainParticipant,
) -> (*mut ZeroDdsSubscriber, ZeroDdsDataReaderQos) {
    // SAFETY: `dp` is live; the QoS structs are plain data written by the calls.
    unsafe {
        let s = zerodds_dp_create_subscriber(dp, ptr::null());
        assert!(!s.is_null(), "subscriber");
        let mut qos: ZeroDdsDataReaderQos = core::mem::zeroed();
        assert_eq!(zerodds_sub_get_default_datareader_qos(s, &mut qos), OK);
        qos.reader_data_lifecycle.autopurge_disposed_samples_delay =
            ZeroDdsDuration { sec: 9, nanosec: 0 };
        assert_eq!(zerodds_sub_set_default_datareader_qos(s, &qos), OK);
        let mut default: ZeroDdsDataReaderQos = core::mem::zeroed();
        assert_eq!(zerodds_sub_get_default_datareader_qos(s, &mut default), OK);
        (s, default)
    }
}

/// The QoS of a writer.
///
/// # Safety
/// `w` is a live writer.
unsafe fn writer_qos(w: *mut ZeroDdsDataWriter) -> ZeroDdsDataWriterQos {
    assert!(!w.is_null(), "writer");
    // SAFETY: plain data written by the call; `w` live per the contract.
    unsafe {
        let mut qos: ZeroDdsDataWriterQos = core::mem::zeroed();
        assert_eq!(zerodds_dw_get_qos(w, &mut qos), OK);
        qos
    }
}

/// The QoS of a reader.
///
/// # Safety
/// `r` is a live reader.
unsafe fn reader_qos(r: *mut ZeroDdsDataReader) -> ZeroDdsDataReaderQos {
    assert!(!r.is_null(), "reader");
    // SAFETY: plain data written by the call; `r` live per the contract.
    unsafe {
        let mut qos: ZeroDdsDataReaderQos = core::mem::zeroed();
        assert_eq!(zerodds_dr_get_qos(r, &mut qos), OK);
        qos
    }
}

/// The policies of a writer's QoS the checks look at: DEADLINE, LIFESPAN,
/// DURABILITY and OWNERSHIP_STRENGTH.
fn writer_policies(q: &ZeroDdsDataWriterQos) -> ((i32, u32), (i32, u32), u32, i32) {
    (
        pair(q.deadline.period),
        pair(q.lifespan.duration),
        q.durability.kind,
        q.ownership_strength.value,
    )
}

/// The policies of a reader's QoS the checks look at: DEADLINE, DURABILITY
/// and `autopurge_disposed_samples_delay`.
fn reader_policies(q: &ZeroDdsDataReaderQos) -> ((i32, u32), u32, (i32, u32)) {
    (
        pair(q.deadline.period),
        q.durability.kind,
        pair(q.reader_data_lifecycle.autopurge_disposed_samples_delay),
    )
}

/// The checks of one run: the endpoints a participant creates with NULL, the
/// DEFAULT placeholder, the USE_TOPIC_QOS placeholder and a QoS value, on a
/// topic, on a ContentFilteredTopic and through the typed (built-in type)
/// calls; `from_topic` is what the setting is expected to be.
fn endpoints(from_topic: bool) {
    let lease = zerodds_test_domains::lease_domain();
    // SAFETY: every handle comes from the call above its use and is checked;
    // the strings and QoS values outlive the calls that read them; the
    // participant is deleted once at the end.
    unsafe {
        let dp = participant(lease.id());
        assert_eq!(
            (*dp)
                .rt
                .as_ref()
                .expect("a runtime")
                .config
                .endpoint_qos_from_topic,
            from_topic,
            "the setting reaches the participant's runtime"
        );
        let tq = topic_qos(dp);
        let topic = zerodds_dp_create_topic(
            dp,
            cstr("CEndpointQosFromTopic").as_ptr(),
            cstr("CEndpointQosProbe").as_ptr(),
            &tq,
        );
        assert!(!topic.is_null(), "topic");
        let (p, dw_default) = publisher(dp);
        let (s, dr_default) = subscriber(dp);

        // Writers. USE_TOPIC_QOS: the publisher's default with the topic's
        // policies over it, under both settings. The default's own DEADLINE,
        // LIFESPAN and DURABILITY are not the topic's.
        let combined = (THREE_SECONDS, FIVE_SECONDS, TRANSIENT_LOCAL, 7);
        let default_alone = writer_policies(&dw_default);
        assert_eq!(default_alone.3, 7);
        assert!(
            default_alone.0 != THREE_SECONDS
                && default_alone.1 != FIVE_SECONDS
                && default_alone.2 != TRANSIENT_LOCAL,
            "the default differs from the topic in the policies checked"
        );
        let defaulted = if from_topic { combined } else { default_alone };
        let w_null = writer_qos(zerodds_pub_create_datawriter(p, topic, ptr::null()));
        let w_default = writer_qos(zerodds_pub_create_datawriter(
            p,
            topic,
            zerodds_datawriter_qos_default(),
        ));
        let w_topic = writer_qos(zerodds_pub_create_datawriter(
            p,
            topic,
            zerodds_datawriter_qos_use_topic_qos(),
        ));
        let w_value = writer_qos(zerodds_pub_create_datawriter(p, topic, &dw_default));
        assert_eq!(writer_policies(&w_topic), combined, "USE_TOPIC_QOS");
        assert_eq!(
            writer_policies(&w_null),
            defaulted,
            "NULL, from_topic {from_topic}"
        );
        assert_eq!(
            writer_policies(&w_default),
            defaulted,
            "DATAWRITER_QOS_DEFAULT, from_topic {from_topic}"
        );
        // A value is taken as it is: the default's DEADLINE, not the topic's.
        assert_eq!(
            writer_policies(&w_value),
            default_alone,
            "a QoS value, from_topic {from_topic}"
        );

        // Readers, also on a ContentFilteredTopic of the topic: its Topic QoS
        // is the related topic's.
        let r_combined = (THREE_SECONDS, TRANSIENT_LOCAL, NINE_SECONDS);
        let r_default_alone = reader_policies(&dr_default);
        assert!(
            r_default_alone.0 != THREE_SECONDS
                && r_default_alone.1 != TRANSIENT_LOCAL
                && r_default_alone.2 == NINE_SECONDS,
            "the default differs from the topic in the policies checked"
        );
        let r_defaulted = if from_topic {
            r_combined
        } else {
            r_default_alone
        };
        let r_null = reader_qos(zerodds_sub_create_datareader(s, topic, ptr::null()));
        let r_default = reader_qos(zerodds_sub_create_datareader(
            s,
            topic,
            zerodds_datareader_qos_default(),
        ));
        let r_topic = reader_qos(zerodds_sub_create_datareader(
            s,
            topic,
            zerodds_datareader_qos_use_topic_qos(),
        ));
        let r_value = reader_qos(zerodds_sub_create_datareader(s, topic, &dr_default));
        assert_eq!(reader_policies(&r_topic), r_combined, "USE_TOPIC_QOS");
        assert_eq!(
            reader_policies(&r_null),
            r_defaulted,
            "NULL, from_topic {from_topic}"
        );
        assert_eq!(
            reader_policies(&r_default),
            r_defaulted,
            "DATAREADER_QOS_DEFAULT, from_topic {from_topic}"
        );
        assert_eq!(
            reader_policies(&r_value),
            r_default_alone,
            "a QoS value, from_topic {from_topic}"
        );

        // A filter that reads no field needs no type.
        let on = cstr("'on'");
        let cft = zerodds_dp_create_contentfilteredtopic(
            dp,
            cstr("CEndpointQosFromTopicCft").as_ptr(),
            topic,
            cstr("%0 = 'on'").as_ptr(),
            [on.as_ptr()].as_ptr(),
            1,
        );
        assert!(!cft.is_null(), "content-filtered topic");
        let f_null = reader_qos(zerodds_sub_create_datareader_with_cft(s, cft, ptr::null()));
        let f_topic = reader_qos(zerodds_sub_create_datareader_with_cft(
            s,
            cft,
            zerodds_datareader_qos_use_topic_qos(),
        ));
        assert_eq!(
            reader_policies(&f_null),
            r_defaulted,
            "NULL on a ContentFilteredTopic, from_topic {from_topic}"
        );
        assert_eq!(
            reader_policies(&f_topic),
            r_combined,
            "USE_TOPIC_QOS on a ContentFilteredTopic"
        );

        // The typed calls (`_typed_wire`, `_typed`) through the endpoints of a
        // built-in type.
        let typed_topic = zerodds_dp_create_builtin_topic(
            dp,
            cstr("CEndpointQosFromTopicTyped").as_ptr(),
            ZERODDS_BUILTIN_STRING,
            &tq,
        );
        assert!(!typed_topic.is_null(), "built-in topic");
        let t_null = writer_qos(zerodds_pub_create_builtin_datawriter(
            p,
            typed_topic,
            ptr::null(),
        ));
        let t_topic = writer_qos(zerodds_pub_create_builtin_datawriter(
            p,
            typed_topic,
            zerodds_datawriter_qos_use_topic_qos(),
        ));
        let tr_null = reader_qos(zerodds_sub_create_builtin_datareader(
            s,
            typed_topic,
            ptr::null(),
        ));
        let tr_topic = reader_qos(zerodds_sub_create_builtin_datareader(
            s,
            typed_topic,
            zerodds_datareader_qos_use_topic_qos(),
        ));
        assert_eq!(writer_policies(&t_topic), combined, "typed USE_TOPIC_QOS");
        assert_eq!(
            writer_policies(&t_null),
            defaulted,
            "typed NULL, from_topic {from_topic}"
        );
        assert_eq!(
            reader_policies(&tr_topic),
            r_combined,
            "typed USE_TOPIC_QOS"
        );
        assert_eq!(
            reader_policies(&tr_null),
            r_defaulted,
            "typed NULL, from_topic {from_topic}"
        );

        delete(dp);
    }
}

/// DDS 1.4 §2.2.2.4.1.5, §2.2.2.5.2.5 and `dcps.endpoint_qos_from_topic`:
/// NULL and the DEFAULT placeholder are the default alone without the
/// setting and the default with the Topic QoS over it with it;
/// USE_TOPIC_QOS is the latter and a QoS value is taken as it is under both.
#[test]
fn dcps_2_2_2_4_1_5_null_and_the_default_placeholder_follow_endpoint_qos_from_topic() {
    if let Some(expected) = std::env::var_os(CHILD) {
        let source = zerodds_dcps::runtime::ConfigSource::from_standard_paths()
            .expect("the settings of the standard paths");
        if let Some(value) = source.var(SETTING) {
            println!(
                "a file of the standard paths sets dcps.endpoint_qos_from_topic ({value}); \
                 the variable decides nothing here"
            );
            return;
        }
        endpoints(expected == "1");
        return;
    }
    for (setting, expected) in [(None, "0"), (Some("1"), "1"), (Some("true"), "1")] {
        let mut child = Command::new(std::env::current_exe().expect("this test binary"));
        child
            .args(["--exact", SETTING_TEST, "--nocapture", "--test-threads=1"])
            .env(CHILD, expected);
        match setting {
            Some(value) => child.env(SETTING, value),
            None => child.env_remove(SETTING),
        };
        let output = child.output().expect("the child run");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "child run with {SETTING}={setting:?}:\n{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

/// The four placeholders are fixed addresses, distinct from each other.
#[test]
fn dcps_2_2_2_4_1_5_the_placeholders_are_fixed_distinct_addresses() {
    let writer = [
        zerodds_datawriter_qos_default(),
        zerodds_datawriter_qos_use_topic_qos(),
    ];
    let reader = [
        zerodds_datareader_qos_default(),
        zerodds_datareader_qos_use_topic_qos(),
    ];
    assert!(writer.iter().all(|p| !p.is_null()) && reader.iter().all(|p| !p.is_null()));
    assert_eq!(writer[0], zerodds_datawriter_qos_default());
    assert_eq!(writer[1], zerodds_datawriter_qos_use_topic_qos());
    assert_eq!(reader[0], zerodds_datareader_qos_default());
    assert_eq!(reader[1], zerodds_datareader_qos_use_topic_qos());
    let all = [
        writer[0] as usize,
        writer[1] as usize,
        reader[0] as usize,
        reader[1] as usize,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b, "two placeholders share an address");
        }
    }
}

/// DDS 1.4 §2.2.2.4.1.15, §2.2.2.5.2.15: `set_default_*_qos` with
/// `*_QOS_DEFAULT` goes back to the initial default, and `set_qos` with it is
/// the factory's default, as NULL is; `*_QOS_USE_TOPIC_QOS` belongs to the
/// creation alone and is refused there with BAD_PARAMETER.
#[test]
fn dcps_2_2_2_4_1_15_the_placeholders_in_set_qos_and_set_default_qos() {
    let lease = zerodds_test_domains::lease_domain();
    // SAFETY: every handle comes from the call above its use and is checked;
    // the participant is deleted once at the end.
    unsafe {
        let dp = participant(lease.id());
        let topic = zerodds_dp_create_topic(
            dp,
            cstr("CEndpointQosPlaceholders").as_ptr(),
            cstr("CEndpointQosProbe").as_ptr(),
            ptr::null(),
        );
        assert!(!topic.is_null(), "topic");
        let (p, dw_default) = publisher(dp);
        let (s, dr_default) = subscriber(dp);

        let w = zerodds_pub_create_datawriter(p, topic, &dw_default);
        assert!(!w.is_null(), "writer");
        assert_eq!(
            zerodds_dw_set_qos(w, zerodds_datawriter_qos_use_topic_qos()),
            BAD_PARAMETER
        );
        assert_eq!(zerodds_dw_set_qos(w, zerodds_datawriter_qos_default()), OK);
        assert_eq!(
            writer_qos(w).ownership_strength.value,
            7,
            "the publisher's default"
        );
        assert_eq!(
            zerodds_pub_set_default_datawriter_qos(p, zerodds_datawriter_qos_use_topic_qos()),
            BAD_PARAMETER
        );
        assert_eq!(
            zerodds_pub_set_default_datawriter_qos(p, zerodds_datawriter_qos_default()),
            OK
        );
        let mut reset: ZeroDdsDataWriterQos = core::mem::zeroed();
        assert_eq!(zerodds_pub_get_default_datawriter_qos(p, &mut reset), OK);
        assert_eq!(reset.ownership_strength.value, 0, "the initial default");

        let r = zerodds_sub_create_datareader(s, topic, &dr_default);
        assert!(!r.is_null(), "reader");
        assert_eq!(
            zerodds_dr_set_qos(r, zerodds_datareader_qos_use_topic_qos()),
            BAD_PARAMETER
        );
        assert_eq!(zerodds_dr_set_qos(r, zerodds_datareader_qos_default()), OK);
        assert_eq!(
            pair(
                reader_qos(r)
                    .reader_data_lifecycle
                    .autopurge_disposed_samples_delay
            ),
            NINE_SECONDS,
            "the subscriber's default"
        );
        assert_eq!(
            zerodds_sub_set_default_datareader_qos(s, zerodds_datareader_qos_use_topic_qos()),
            BAD_PARAMETER
        );
        assert_eq!(
            zerodds_sub_set_default_datareader_qos(s, zerodds_datareader_qos_default()),
            OK
        );
        let mut reset: ZeroDdsDataReaderQos = core::mem::zeroed();
        assert_eq!(zerodds_sub_get_default_datareader_qos(s, &mut reset), OK);
        assert_ne!(
            pair(reset.reader_data_lifecycle.autopurge_disposed_samples_delay),
            NINE_SECONDS,
            "the initial default"
        );

        delete(dp);
    }
}

/// A DATA_REPRESENTATION policy holding `ids`.
fn representation(ids: &[i16]) -> ZeroDdsDataRepresentationQosPolicy {
    let mut policy = ZeroDdsDataRepresentationQosPolicy {
        is_set: 1,
        count: u8::try_from(ids.len()).unwrap(),
        ids: [0; 8],
    };
    policy.ids[..ids.len()].copy_from_slice(ids);
    policy
}

/// The list a DATA_REPRESENTATION policy holds, `None` when it is not set.
fn representation_of(policy: ZeroDdsDataRepresentationQosPolicy) -> Option<Vec<i16>> {
    (policy.is_set != 0).then(|| policy.ids[..usize::from(policy.count)].to_vec())
}

/// DDS 1.4 §2.2.2.4.1.17, §2.2.2.5.2.17: `zerodds_pub_copy_from_topic_qos`
/// and `zerodds_sub_copy_from_topic_qos` copy what `*_QOS_USE_TOPIC_QOS`
/// copies, so that the default with them over it is the QoS USE_TOPIC_QOS
/// gives. TOPIC_DATA stays the endpoint's (the C copies took it from the
/// topic); of DATA_REPRESENTATION a writer takes the first element of the
/// topic's list, a reader the list, an empty list being XCDR (XTypes 1.3
/// §7.6.3.1.1; the C copies left it alone).
#[test]
fn dcps_2_2_2_4_1_17_copy_from_topic_qos_over_the_default_is_use_topic_qos() {
    let lease = zerodds_test_domains::lease_domain();
    let topic_data = *b"topic";
    // SAFETY: every handle comes from the call above its use and is checked;
    // `topic_data` and the QoS values outlive the calls that read them; the
    // participant is deleted once at the end.
    unsafe {
        let dp = participant(lease.id());
        let mut tq = topic_qos(dp);
        tq.topic_data = ZeroDdsUserDataQosPolicy {
            value: topic_data.as_ptr(),
            value_len: topic_data.len(),
        };
        tq.data_representation = representation(&[2, 0]);
        let topic = zerodds_dp_create_topic(
            dp,
            cstr("CEndpointQosCopyFromTopic").as_ptr(),
            cstr("CEndpointQosProbe").as_ptr(),
            &tq,
        );
        assert!(!topic.is_null(), "topic");
        let (p, mut dw) = publisher(dp);
        let (s, mut dr) = subscriber(dp);

        assert_eq!(zerodds_pub_copy_from_topic_qos(p, &mut dw, &tq), OK);
        assert_eq!(zerodds_sub_copy_from_topic_qos(s, &mut dr, &tq), OK);
        assert_eq!(
            writer_policies(&dw),
            (THREE_SECONDS, FIVE_SECONDS, TRANSIENT_LOCAL, 7),
            "the topic's policies over the writer default"
        );
        assert_eq!(
            reader_policies(&dr),
            (THREE_SECONDS, TRANSIENT_LOCAL, NINE_SECONDS),
            "the topic's policies over the reader default"
        );
        assert_eq!(dw.topic_data.value_len, 0, "TOPIC_DATA is not copied");
        assert_eq!(dr.topic_data.value_len, 0, "TOPIC_DATA is not copied");
        assert_eq!(representation_of(dw.data_representation), Some(vec![2]));
        assert_eq!(representation_of(dr.data_representation), Some(vec![2, 0]));

        let copied = writer_qos(zerodds_pub_create_datawriter(p, topic, &dw));
        let use_topic = writer_qos(zerodds_pub_create_datawriter(
            p,
            topic,
            zerodds_datawriter_qos_use_topic_qos(),
        ));
        assert_eq!(
            dw_qos_from_c(&copied),
            dw_qos_from_c(&use_topic),
            "the default with copy_from_topic_qos over it is DATAWRITER_QOS_USE_TOPIC_QOS"
        );
        let copied = reader_qos(zerodds_sub_create_datareader(s, topic, &dr));
        let use_topic = reader_qos(zerodds_sub_create_datareader(
            s,
            topic,
            zerodds_datareader_qos_use_topic_qos(),
        ));
        assert_eq!(
            dr_qos_from_c(&copied),
            dr_qos_from_c(&use_topic),
            "the default with copy_from_topic_qos over it is DATAREADER_QOS_USE_TOPIC_QOS"
        );

        // An empty list is the single element XCDR, for a writer and a reader.
        let mut empty = tq;
        empty.data_representation = representation(&[]);
        assert_eq!(zerodds_pub_copy_from_topic_qos(p, &mut dw, &empty), OK);
        assert_eq!(zerodds_sub_copy_from_topic_qos(s, &mut dr, &empty), OK);
        assert_eq!(representation_of(dw.data_representation), Some(vec![0]));
        assert_eq!(representation_of(dr.data_representation), Some(vec![0]));

        // The placeholders are no QoS to write into.
        assert_eq!(
            zerodds_pub_copy_from_topic_qos(
                p,
                zerodds_datawriter_qos_use_topic_qos().cast_mut(),
                &tq
            ),
            BAD_PARAMETER
        );
        assert_eq!(
            zerodds_sub_copy_from_topic_qos(s, zerodds_datareader_qos_default().cast_mut(), &tq),
            BAD_PARAMETER
        );

        delete(dp);
    }
}
