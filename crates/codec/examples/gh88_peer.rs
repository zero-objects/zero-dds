// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
// zerodds-lint: allow no_dyn_in_safe (the error type of an example binary's main and run functions)
//! The ZeroDDS side of the live measurement of GitHub #88: the types of the
//! issue, defined with `derive(DdsType)`, between a ZeroDDS participant and
//! a Cyclone DDS 11.1.0 peer built against `idlc`'s type support for the
//! same IDL (`tools/interop-live-peers`, section `gh88`).
//!
//! ```text
//! gh88_peer pub|sub [-d <domain>] [-t <topic>] [-x 1|2] [--secs <n>]
//!           [--case union-enum|union-enum-octet|union-struct-branches]
//! ```
//!
//! The participant is created as the issue creates it, with
//! `RuntimeConfig::from_standard_paths()` and nothing set on it afterwards:
//! no `set_minimal_type_flags_kept`, no `key_must_understand` written in
//! code. The TypeObject forms come from the settings alone
//! (`ZERODDS_CODEC_DIALECT=cyclone`, or `wire.codec_dialect: cyclone` in a
//! `zerodds.yaml`). `-x` sets the data representation of the topic
//! (`TopicQos::data_representation`, 2 is XCDR2), as `-x` of the Cyclone
//! peer does; without it the runtime's default offer stands.
//!
//! Cases, all of the module `interoperability::test`, topic type
//! `MyStruct` or `WithUnion`:
//!
//! - `union-enum`: the types as the issue wrote them, `A(u8)` without an
//!   attribute: IDL `uint8 a;`, the IDL of #88
//!   (`tools/interop-live-peers/cases/gh88-union-enum/type.idl`; a `u8` is
//!   `uint8` since projector #14231);
//! - `union-enum-octet`: the same with `#[dds(idl = "octet")]` on the
//!   branch `a`: IDL `octet a;` (`cases/gh88-union-enum-octet/type.idl`),
//!   which is another type than the issue's `uint8 a;` (`TK_BYTE`,
//!   `TK_UINT8`), and what `A(u8)` was before #14231;
//! - `union-struct-branches`: a `@final @nested` union whose two branches
//!   are structures, the last member of the topic type
//!   (`cases/gh88-union-struct-branches/type.idl`).
//!
//! Output, in the lines `tools/interop-live-peers/table.py` reads:
//! `on_publication_matched() current_count=<n>`, `WRITE <n>`,
//! `on_subscription_matched() current_count=<n>`, `sample_received()` with
//! `Received sample is the same as loaded` or `... is not the same as
//! loaded: expected <a> got <b>`, `on_inconsistent_topic() total_count=<n>`,
//! and once at the start the identifiers the topic announces
//! (`TYPE complete=<hex>`).

#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::fmt::Debug;
use std::time::{Duration, Instant};

use zerodds_codec::DdsType;
use zerodds_dcps::qos::{ReliabilityKind, ReliabilityQosPolicy};
use zerodds_dcps::runtime::RuntimeConfig;
use zerodds_dcps::{
    DATAREADER_QOS_USE_TOPIC_QOS, DATAWRITER_QOS_USE_TOPIC_QOS, DomainParticipantFactory,
    DomainParticipantQos, PUBLISHER_QOS_DEFAULT, SUBSCRIBER_QOS_DEFAULT, TopicQos,
};

/// The discriminator of #88.
#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(
    name = "interoperability::test::MyUnionDiscriminator",
    extensibility = "final"
)]
enum MyUnionDiscriminator {
    #[dds(name = "MY_UNION_DISCRIMINATOR_A")]
    A = 0,
    #[dds(name = "MY_UNION_DISCRIMINATOR_B")]
    B = 1,
    #[dds(name = "MY_UNION_DISCRIMINATOR_C")]
    C = 2,
}

/// The union of #88 as the issue's Rust code declares it: `A(u8)` is
/// `uint8 a;`, as its IDL has it.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
enum MyUnion {
    #[dds(case = MyUnionDiscriminator::A, name = "a")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

/// The topic type of #88.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
struct MyStruct {
    my_union: MyUnion,
}

/// The union with `octet a;`: `A(u8)` with `#[dds(idl = "octet")]`.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::MyUnion",
    extensibility = "final",
    nested,
    discriminator = "MyUnionDiscriminator"
)]
enum MyUnionOctet {
    #[dds(case = MyUnionDiscriminator::A, name = "a", idl = "octet")]
    A(u8),
    #[dds(case = MyUnionDiscriminator::B, name = "b")]
    B(u16),
    #[dds(case = MyUnionDiscriminator::C, name = "c")]
    C(u32),
}

/// The topic type of #88 over [`MyUnionOctet`].
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::MyStruct", extensibility = "final")]
struct MyStructOctet {
    my_union: MyUnionOctet,
}

/// The discriminator of the union with two structure branches.
#[derive(DdsType, Debug, Clone, Copy, PartialEq, Eq)]
#[dds(name = "interoperability::test::BranchKind", extensibility = "final")]
enum BranchKind {
    #[dds(name = "BRANCH_KIND_A")]
    A,
    #[dds(name = "BRANCH_KIND_B")]
    B,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::BranchA",
    extensibility = "final",
    nested
)]
struct BranchA {
    count: i32,
    ratio: f64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::BranchB",
    extensibility = "final",
    nested
)]
struct BranchB {
    name: String,
    flag: bool,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::Header",
    extensibility = "final",
    nested
)]
struct Header {
    serial: u32,
    stamp: i64,
}

#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(
    name = "interoperability::test::TwoStructs",
    extensibility = "final",
    nested,
    discriminator = "BranchKind"
)]
enum TwoStructs {
    #[dds(case = BranchKind::A, name = "a")]
    A(BranchA),
    #[dds(case = BranchKind::B, name = "b")]
    B(BranchB),
}

/// The topic type whose last member is the union with two structure
/// branches.
#[derive(DdsType, Debug, Clone, PartialEq)]
#[dds(name = "interoperability::test::WithUnion", extensibility = "final")]
struct WithUnion {
    header: Header,
    body: TwoStructs,
}

struct Options {
    publish: bool,
    domain: i32,
    topic: String,
    representation: Option<i16>,
    secs: u64,
    case: String,
}

fn options() -> Result<Options, String> {
    let mut args = std::env::args().skip(1);
    let publish = match args.next().as_deref() {
        Some("pub") => true,
        Some("sub") => false,
        _ => return Err(String::from("pub or sub first")),
    };
    let mut out = Options {
        publish,
        domain: 0,
        topic: String::from("test"),
        representation: None,
        secs: 15,
        case: String::from("union-enum"),
    };
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| format!("{flag} without a value"))?;
        match flag.as_str() {
            "-d" => out.domain = value.parse().map_err(|_| format!("-d {value}"))?,
            "-t" => out.topic = value,
            // XTypes 1.3 §7.6.3.1.1: XCDR is 0, XCDR2 is 2.
            "-x" => {
                out.representation = Some(match value.as_str() {
                    "1" => 0,
                    "2" => 2,
                    _ => return Err(format!("-x {value}")),
                });
            }
            "--secs" => out.secs = value.parse().map_err(|_| format!("--secs {value}"))?,
            "--case" => out.case = value,
            _ => return Err(format!("unknown {flag}")),
        }
    }
    Ok(out)
}

fn main() {
    let options = match options() {
        Ok(options) => options,
        Err(why) => {
            eprintln!(
                "usage: gh88_peer pub|sub [-d <domain>] [-t <topic>] [-x 1|2] [--secs <n>] \
                 [--case union-enum|union-enum-octet|union-struct-branches]: {why}"
            );
            std::process::exit(2);
        }
    };
    let result = match options.case.as_str() {
        "union-enum" => run(
            &options,
            MyStruct {
                my_union: MyUnion::B(u16::MAX / 2),
            },
        ),
        "union-enum-octet" => run(
            &options,
            MyStructOctet {
                my_union: MyUnionOctet::B(u16::MAX / 2),
            },
        ),
        "union-struct-branches" => run(
            &options,
            WithUnion {
                header: Header {
                    serial: 7,
                    stamp: -2,
                },
                body: TwoStructs::B(BranchB {
                    name: String::from("nested"),
                    flag: true,
                }),
            },
        ),
        other => Err(format!("unknown case {other}").into()),
    };
    if let Err(error) = result {
        eprintln!("ERROR {error}");
        std::process::exit(1);
    }
}

fn run<T>(options: &Options, value: T) -> Result<(), Box<dyn std::error::Error>>
where
    T: zerodds_dcps::DdsType + Debug + Clone + PartialEq + Send + Sync + 'static,
{
    let config = RuntimeConfig::from_standard_paths()?;
    let participant = DomainParticipantFactory::instance().create_participant_with_config(
        options.domain,
        DomainParticipantQos::default(),
        config,
    )?;
    let qos = TopicQos {
        reliability: ReliabilityQosPolicy {
            kind: ReliabilityKind::Reliable,
            ..TopicQos::default().reliability
        },
        data_representation: options.representation.map(|r| vec![r]),
        ..TopicQos::default()
    };
    let topic = participant.create_topic::<T>(&options.topic, qos)?;
    println!("Create topic: {} ({})", options.topic, T::type_name());
    let form = participant.type_object_form();
    println!(
        "TYPE complete={:?} form={form:?}",
        T::type_identifier_in(form)
    );
    let deadline = Instant::now() + Duration::from_secs(options.secs);
    let mut inconsistent = 0;
    let mut matched = 0;
    let mut written = 0usize;
    let mut received = 0usize;
    if options.publish {
        let writer = participant
            .create_publisher(PUBLISHER_QOS_DEFAULT)
            .create_datawriter(&topic, DATAWRITER_QOS_USE_TOPIC_QOS)?;
        println!("Create writer for topic: {}", options.topic);
        let mut tick = 0u64;
        while Instant::now() < deadline {
            report_inconsistent(&topic, &mut inconsistent);
            let now = writer.get_publication_matched_status()?.current_count;
            if now != matched {
                matched = now;
                println!("on_publication_matched() current_count={matched}");
            }
            // A sample every 200 ms once a reader is matched, as the
            // Cyclone peer writes.
            if matched > 0 && tick.is_multiple_of(4) {
                match writer.write(&value) {
                    Ok(()) => {
                        println!("WRITE {written}");
                        written += 1;
                    }
                    Err(error) => println!("ERROR write: {error:?}"),
                }
            }
            tick += 1;
            std::thread::sleep(Duration::from_millis(50));
        }
    } else {
        let reader = participant
            .create_subscriber(SUBSCRIBER_QOS_DEFAULT)
            .create_datareader(&topic, DATAREADER_QOS_USE_TOPIC_QOS)?;
        println!("Create reader for topic: {}", options.topic);
        while Instant::now() < deadline {
            report_inconsistent(&topic, &mut inconsistent);
            let now = reader.get_subscription_matched_status()?.current_count;
            if now != matched {
                matched = now;
                println!("on_subscription_matched() current_count={matched}");
            }
            for sample in reader.take()? {
                received += 1;
                println!("sample_received()");
                if sample == value {
                    println!("Received sample is the same as loaded");
                } else {
                    println!(
                        "Received sample is not the same as loaded: expected {value:?} got {sample:?}"
                    );
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    println!(
        "{} matched={matched} written={written} received={received} inconsistent={inconsistent}",
        if options.publish { "pub" } else { "sub" }
    );
    Ok(())
}

fn report_inconsistent<T: zerodds_dcps::DdsType>(topic: &zerodds_dcps::Topic<T>, seen: &mut i32) {
    let total = topic.inconsistent_topic_status().total_count;
    if total != *seen {
        *seen = total;
        println!("on_inconsistent_topic() total_count={total}");
    }
}
