// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors
//! The table of `docs/wire-axis-flags.md`, written from the same search
//! `interop-results --dialects` prints.
//!
//! The document said "Regenerate the whole table with `--dialects`", and
//! `--dialects` prints one block per system and encoding; the table was
//! copied out of those blocks by hand. By arc 30 fifteen of its cells
//! outside the Cyclone columns no longer said what the blocks said
//! (projector #12890). [`derive()`] runs the search of
//! [`crate::dialect_fit::fit`] once per column of the table, [`table`]
//! and [`totals`] render it, and [`rewrite`] puts both into the
//! document's text:
//!
//! ```text
//! interop-results --axis-table         print the totals and the table
//! interop-results --write-axis-table   write both into docs/wire-axis-flags.md
//! ```
//!
//! `interop-results --verify` compares the committed document with
//! [`rewrite`] of it and names it when they differ; so does
//! `--verify-axis-table` alone, the weekly job `interop-results-axis-table`
//! (ci/weekly-old-suite.yml), and `--verify-tree` is `--verify` without it.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use zerodds_ast_layout::Encoding;

use crate::Case;
use crate::assemble::Inputs;
use crate::dialect_fit::{self, AXES, Fit};
use crate::systems::SYSTEMS;

/// Where the document is, from the repository root.
pub const DOCUMENT: &str = "docs/wire-axis-flags.md";

/// The table's columns: a system, an encoding and the heading.
///
/// HDDS is measured and gated and has no column here; the document says
/// why ("What is not in here yet").
pub const COLUMNS: [(&str, Encoding, &str); 14] = [
    ("cyclone", Encoding::PlainCdr1, "Cyc¹"),
    ("cyclone", Encoding::PlainCdr2, "Cyc²"),
    ("rti", Encoding::PlainCdr1, "RTI¹"),
    ("rti", Encoding::PlainCdr2, "RTI²"),
    ("fastdds", Encoding::PlainCdr1, "FD¹"),
    ("fastdds", Encoding::PlainCdr2, "FD²"),
    ("opendds", Encoding::PlainCdr1, "ODDS¹"),
    ("opendds", Encoding::PlainCdr2, "ODDS²"),
    ("opensplice", Encoding::PlainCdr1, "OSPL¹"),
    ("omniorb", Encoding::PlainCdr1, "omni"),
    ("tao", Encoding::PlainCdr1, "TAO"),
    ("jacorb", Encoding::PlainCdr1, "Jac"),
    ("ros-fastrtps", Encoding::PlainCdr1, "ros-f"),
    ("ros-cyclone", Encoding::PlainCdr1, "ros-c"),
];

/// The flag that sets an axis of [`dialect_fit::AXES`], as the three
/// tools spell it (`zerodds_ast_layout::axes::AxisFlag::flag_name`), or
/// why there is none: `(compose option)` for the one the document
/// explains as such, `(dialect only)` for an answer only a dialect
/// gives.
#[must_use]
pub fn flag(axis: &str) -> &'static str {
    match axis {
        "length-codes" => "--length-codes",
        "collection-delimiters" => "--collection-delimiters",
        "map-delimiter" => "--map-delimiter",
        "wstring-counts" | "wstring-terminator" => "--wstring-length",
        "wstring-unit" | "wstring-unit-order" => "--wstring-units",
        "wchar-framing" => "--wchar-framing",
        "wchar-width" => "--wchar-width",
        "pl-cdr1-headers" => "--pl-cdr1-headers",
        "pid-flags" | "must-understand" => "--pid-flags",
        "enum-holder" => "--enum-holder",
        "union-labels" => "--union-labels",
        "map-entries" => "--map-entries",
        "enumerator-value" => "--enumerator-value",
        "union-framing" => "--union-framing",
        "short-pid-range" => "--short-pid-range",
        "fixed-digits" => "--fixed-digits",
        "default-extensibility" => "--default-extensibility",
        "map-length" => "--map-length",
        "key-holder" | "key-holder-nesting" => "--key-holder",
        "key-holder-order" => "--key-holder-order",
        "element-padding" => "--element-padding",
        "aggregate-delimiter" => "--aggregate-delimiter",
        "sequence-element-delimiter" => "--sequence-element-delimiter",
        "wstring-code-units" => "--wstring-code-units",
        "hashed-id-counter" => "(compose option)",
        _ => "(dialect only)",
    }
}

/// One column's search.
pub struct Column {
    /// The heading.
    pub label: &'static str,
    /// What the search found.
    pub fit: Fit,
}

/// How many searches run at once. One after another the fourteen took
/// 442 s on the Linux test host; all fourteen at once ran past the
/// 8 GB its reservation granted and were killed (projector #12916).
const WORKERS: usize = 4;

/// Run the search for every column of [`COLUMNS`], `WORKERS` at a
/// time.
///
/// # Errors
/// A column names a system [`SYSTEMS`] does not hold, or a system has no
/// recorded row in that encoding.
pub fn derive(cases: &[Case], inputs: &Inputs) -> Result<Vec<Column>, String> {
    let mut work = Vec::new();
    for (id, encoding, label) in COLUMNS {
        let system = SYSTEMS
            .iter()
            .find(|system| system.id == id)
            .ok_or_else(|| format!("{DOCUMENT}: no system `{id}`"))?;
        let rows: Vec<dialect_fit::Row> =
            dialect_fit::rows(system, cases, &inputs.foreign, &inputs.orbs)
                .into_iter()
                .filter(|row| row.encoding == encoding)
                .collect();
        if rows.is_empty() {
            return Err(format!(
                "{DOCUMENT}: `{id}` has no row for the column {label}"
            ));
        }
        work.push((system, encoding, label, rows));
    }
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<Option<Column>>> = Mutex::new(work.iter().map(|_| None).collect());
    let workers = WORKERS.min(work.len());
    let finished = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some((system, encoding, label, rows)) = work.get(at) else {
                            return;
                        };
                        let seeds = dialect_fit::dialect_seeds(*encoding);
                        let column = Column {
                            label,
                            fit: dialect_fit::fit(system, cases, rows, &seeds),
                        };
                        if let Ok(mut done) = done.lock() {
                            done[at] = Some(column);
                        }
                    }
                })
            })
            .collect();
        handles.into_iter().all(|handle| handle.join().is_ok())
    });
    if !finished {
        return Err(format!("{DOCUMENT}: the search of a column panicked"));
    }
    done.into_inner()
        .map_err(|_| format!("{DOCUMENT}: the searches' results are poisoned"))?
        .into_iter()
        .collect::<Option<Vec<Column>>>()
        .ok_or_else(|| format!("{DOCUMENT}: a column has no search"))
}

/// The document's sentence of totals, in bold.
#[must_use]
pub fn totals(columns: &[Column]) -> String {
    let rows: usize = columns.iter().map(|column| column.fit.rows).sum();
    let same: usize = columns.iter().map(|column| column.fit.answers.same()).sum();
    let padding: usize = columns
        .iter()
        .map(|column| column.fit.answers.padding_only())
        .sum();
    let missed: usize = columns
        .iter()
        .map(|column| column.fit.answers.missed())
        .sum();
    format!(
        "**{} system/encoding columns, {rows} recorded rows, {same} reproduced byte-for-byte, \
         {padding} padding-only, {missed} missed.**",
        columns.len()
    )
}

/// The table: one row per axis in name order, a value in parentheses
/// where no recorded row pins it, the axis name in bold where the
/// columns hold more than one value.
#[must_use]
pub fn table(columns: &[Column]) -> String {
    let mut out = String::from("| Achse | Flag |");
    for column in columns {
        out.push_str(&format!(" {} |", column.label));
    }
    out.push_str("\n|---|---|");
    for _ in columns {
        out.push_str("---|");
    }
    out.push('\n');
    let mut axes: Vec<&dialect_fit::Axis> = AXES.iter().collect();
    axes.sort_by_key(|axis| axis.name);
    for axis in axes {
        let values: Vec<String> = columns
            .iter()
            .map(|column| column.fit.point.value_on(axis))
            .collect();
        let distinct: BTreeSet<&String> = values.iter().collect();
        let name = if distinct.len() > 1 {
            format!("**`{}`**", axis.name)
        } else {
            format!("`{}`", axis.name)
        };
        out.push_str(&format!("| {name} | `{}` |", flag(axis.name)));
        for (column, value) in columns.iter().zip(&values) {
            let pinned = column.fit.pinned.get(axis.name).copied().unwrap_or(false);
            if pinned {
                out.push_str(&format!(" {value} |"));
            } else {
                out.push_str(&format!(" ({value}) |"));
            }
        }
        out.push('\n');
    }
    out
}

/// `document` with its table and its sentence of totals replaced.
///
/// The table is the block of lines from the one that starts with
/// `| Achse | Flag |` to the last line after it that starts with `|`;
/// the sentence is the bold run from `**` to `missed.**`, which may
/// break across lines.
///
/// # Errors
/// The document has no such table or no such sentence.
pub fn rewrite(document: &str, columns: &[Column]) -> Result<String, String> {
    rewrite_with(document, &totals(columns), &table(columns))
}

/// [`rewrite`] with the totals and the table given.
///
/// # Errors
/// As [`rewrite`].
pub fn rewrite_with(document: &str, totals: &str, table: &str) -> Result<String, String> {
    let lines: Vec<&str> = document.split_inclusive('\n').collect();
    let start = lines
        .iter()
        .position(|line| line.starts_with("| Achse | Flag |"))
        .ok_or_else(|| format!("{DOCUMENT}: no line starts with `| Achse | Flag |`"))?;
    let end = start
        + lines[start..]
            .iter()
            .take_while(|line| line.starts_with('|'))
            .count();
    let mut out: String = lines[..start].concat();
    out.push_str(table);
    out.push_str(&lines[end..].concat());
    let marker = " system/encoding columns, ";
    let at = out
        .find(marker)
        .ok_or_else(|| format!("{DOCUMENT}: no sentence of totals"))?;
    let open = out[..at]
        .rfind("**")
        .ok_or_else(|| format!("{DOCUMENT}: the sentence of totals is not bold"))?;
    let close = out[at..]
        .find("missed.**")
        .map(|offset| at + offset + "missed.**".len())
        .ok_or_else(|| format!("{DOCUMENT}: the sentence of totals has no `missed.**`"))?;
    out.replace_range(open..close, totals);
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod tests {
    use super::{AXES, COLUMNS, flag, rewrite_with};
    use crate::systems::SYSTEMS;

    /// Every flag the table names is one the three tools take.
    #[test]
    fn every_flag_is_one_the_tools_take() {
        let names: Vec<&str> = zerodds_ast_layout::axes::AXES
            .iter()
            .map(|axis| axis.flag_name())
            .collect();
        for axis in AXES {
            let flag = flag(axis.name);
            assert!(
                flag.starts_with('(') || names.contains(&flag),
                "`{}` names `{flag}`, which no tool takes",
                axis.name
            );
        }
    }

    /// Every column is a measured system.
    #[test]
    fn every_column_is_a_system() {
        for (id, _, _) in COLUMNS {
            assert!(
                SYSTEMS.iter().any(|system| system.id == id),
                "`{id}` is not a system"
            );
        }
    }

    /// The table and the sentence are replaced, and nothing else.
    #[test]
    fn the_rewrite_replaces_the_table_and_the_totals_only() {
        let document = "# T\n\nCount: **2 system/encoding columns, 9 recorded rows, 8 \
                        reproduced\nbyte-for-byte, 0 padding-only, 1 missed.** Then.\n\n\
                        | Achse | Flag | A |\n|---|---|---|\n| `x` | `--x` | 1 |\n\nAfter.\n";
        let out = rewrite_with(
            document,
            "**3 system/encoding columns, 1 recorded rows, 1 reproduced byte-for-byte, 0 \
             padding-only, 0 missed.**",
            "| Achse | Flag | B |\n|---|---|---|\n| `y` | `--y` | (2) |\n",
        )
        .unwrap();
        assert_eq!(
            out,
            "# T\n\nCount: **3 system/encoding columns, 1 recorded rows, 1 reproduced \
             byte-for-byte, 0 padding-only, 0 missed.** Then.\n\n| Achse | Flag | B |\n\
             |---|---|---|\n| `y` | `--y` | (2) |\n\nAfter.\n"
        );
    }
}
