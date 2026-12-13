// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! `wire.long_double_format` (env `ZERODDS_LONG_DOUBLE_FORMAT`): the form of
//! a FLOAT128 in a user sample, `binary128` (DDS-XTypes 1.3 §7.4.1.1.1
//! Table 31; the default) or `x87` (OpenDDS up to 3.34 and Fast CDR on
//! x86-64). The setting is read from every layer, an unknown spelling is
//! refused, and it is not taken from `wire.codec_dialect`.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};

use zerodds_dcps::runtime::{ConfigSource, RuntimeConfig, SETTINGS, setting_path};
use zerodds_wire::LongDoubleFormat;

fn workdir(leaf: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("long-double-format")
        .join(leaf);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the work directory");
    dir
}

fn cli(list: &[&str]) -> zerodds_config::CommandLine {
    zerodds_config::CommandLine::extract(list.iter().map(|s| (*s).to_string()))
        .expect("valid flags")
        .0
}

fn env_of<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        pairs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| (*v).to_string())
    }
}

fn from_env(pairs: &[(&str, &str)]) -> core::result::Result<RuntimeConfig, String> {
    let source = ConfigSource::from_command_line_with_env(&cli(&[]), env_of(pairs))
        .map_err(|error| error.to_string())?;
    RuntimeConfig::from_source(&source).map_err(|error| error.to_string())
}

#[test]
fn the_setting_has_its_row_in_the_table() {
    assert!(SETTINGS.contains(&("ZERODDS_LONG_DOUBLE_FORMAT", "wire.long_double_format")));
    assert_eq!(
        setting_path("ZERODDS_LONG_DOUBLE_FORMAT"),
        Some("wire.long_double_format")
    );
}

#[test]
fn binary128_is_the_default() {
    assert_eq!(
        RuntimeConfig::default().long_double_format,
        LongDoubleFormat::Binary128
    );
    assert_eq!(
        from_env(&[]).expect("no setting").long_double_format,
        LongDoubleFormat::Binary128
    );
}

#[test]
fn the_environment_names_either_form() {
    for (value, expected) in [
        ("x87", LongDoubleFormat::X87),
        ("binary128", LongDoubleFormat::Binary128),
    ] {
        assert_eq!(
            from_env(&[("ZERODDS_LONG_DOUBLE_FORMAT", value)])
                .expect("a valid form")
                .long_double_format,
            expected,
            "{value}"
        );
    }
}

#[test]
fn a_file_and_a_set_flag_name_the_form() {
    let dir = workdir("file");
    let base = dir.join("zerodds.yaml");
    std::fs::write(&base, "wire:\n  long_double_format: x87\n").expect("the file");
    let files = zerodds_config::Loader::new()
        .base(&base)
        .load()
        .expect("the file loads");
    let config = RuntimeConfig::from_source(&ConfigSource::with_files(files)).expect("valid");
    assert_eq!(config.long_double_format, LongDoubleFormat::X87);

    let source = ConfigSource::from_command_line_with_env(
        &cli(&["--set", "wire.long_double_format=x87"]),
        env_of(&[]),
    )
    .expect("the flag");
    assert_eq!(
        RuntimeConfig::from_source(&source)
            .expect("valid")
            .long_double_format,
        LongDoubleFormat::X87
    );
}

#[test]
fn an_unknown_form_is_refused_by_name() {
    for value in ["x86", "X87", "binary-128", "f128"] {
        let error = from_env(&[("ZERODDS_LONG_DOUBLE_FORMAT", value)])
            .expect_err("a typo changes every FLOAT128 and must not pass as the default");
        assert!(
            error.contains("ZERODDS_LONG_DOUBLE_FORMAT"),
            "{value}: {error}"
        );
    }
}

/// The CPU architecture of the peer decides the form, not its vendor: a
/// codec dialect leaves it where it was.
#[test]
fn a_codec_dialect_does_not_choose_the_form() {
    for dialect in ["fastdds", "opendds", "cyclone"] {
        assert_eq!(
            from_env(&[("ZERODDS_CODEC_DIALECT", dialect)])
                .expect("a dialect")
                .long_double_format,
            LongDoubleFormat::Binary128,
            "{dialect}"
        );
    }
}
