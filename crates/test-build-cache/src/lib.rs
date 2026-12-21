// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! Crate `zerodds-test-build-cache`. Safety classification: **TOOLING**.
//!
//! Builds a test program once per content and keeps it.
//!
//! # Why a crate
//!
//! nextest runs every test in a process of its own, so a `LazyLock` or a
//! `OnceLock` meant to build a test program once per test binary builds it
//! once per test. Found in the code behind the tests at the 25 s limit
//! (projector arc 39, K2, #15124): each of the six test processes of
//! `crates/lang-rules/tests/rust_corpus_compiles.rs` compiled
//! `zerodds-float128` and `zerodds-wire` itself, each C# and F# test of
//! `crates/endpoint-e2e` ran its own `dotnet build`, each Swift test two
//! `swiftc`, into directories named after the process id that nothing
//! removed. The two users, `crates/lang-rules` (its tests) and
//! `crates/endpoint-e2e`, reach this crate without a cycle: it depends on
//! nothing of the workspace.
//!
//! # What an entry is keyed by
//!
//! A [`Key`] is a SHA-256 over everything the build reads: source texts and
//! files, the project file, the version text of the tool (`rustc -vV`,
//! `dotnet --version`, `swiftc --version`, `elixir --version`) and the
//! options. The entry is the directory `<label>-<32 hex digits>` under
//! [`cache_root`]; another input is another entry.
//!
//! # How processes side by side share one build
//!
//! [`build_once`] returns the entry when it exists. Otherwise it takes an
//! exclusive lock on `<entry>.lock` ([`std::fs::File::lock`], `flock(2)` on
//! Linux), looks again, and builds into `<entry>.tmp-<pid>` beside the entry;
//! the finished build is renamed to the entry. Before the rename the build
//! lists its files in `.contents`; an entry is taken only when every file
//! listed there is present, and an entry that lacks one is built again under
//! the lock. A cache that keeps the directories and drops files restored
//! such entries in the weekly coverage job on GitHub (run 50774486664,
//! 21.12.2026: `zd_prelude.hpp`, the Java classes of `org.zerodds.wire` and
//! the `zerodds_float128` rlib missing from their entries; which step
//! removed them is not measured). A process that comes while another one
//! builds waits on the lock and then finds the entry. A build that fails leaves no entry, and the next
//! process builds again. A process killed while it builds releases the lock
//! with its exit; the next process that takes the lock removes what it left.
//!
//! # Where
//!
//! [`cache_root`]: [`CACHE_VARIABLE`] when set; else
//! `$CARGO_TARGET_DIR/zd-test-builds`, the variable at run time and else at
//! compile time; else `target/zd-test-builds` of the workspace. The CI jobs
//! set `CARGO_TARGET_DIR` to a directory that outlives the job
//! (`ci/integration.yml`). Entries of a label that have not been used for
//! [`UNUSED_DAYS`] days are removed when a new entry of that label is built.

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

/// The environment variable that names the cache directory, ahead of
/// `CARGO_TARGET_DIR`.
pub const CACHE_VARIABLE: &str = "ZERODDS_TEST_BUILD_CACHE";

/// Days after which an entry nobody used is removed, when a new entry of its
/// label is built.
pub const UNUSED_DAYS: u64 = 14;

/// The file in an entry whose modification time is its last use.
const USED_STAMP: &str = ".used";

/// The file in an entry that lists the files of its build, one relative path
/// a line; an entry is complete when each of them is present.
const CONTENTS: &str = ".contents";

/// Hex digits of the SHA-256 in an entry's name: 128 bits.
const HEX_DIGITS: usize = 32;

/// Directories [`Key::tree`] does not read: what `dotnet build` and Cargo
/// write into a source directory. Names starting with `.` are skipped too.
const NOT_SOURCES: &[&str] = &["bin", "obj", "target"];

/// The directory the entries and the shared directories live in.
#[must_use]
pub fn cache_root() -> PathBuf {
    if let Some(dir) = non_empty_variable(CACHE_VARIABLE) {
        return dir;
    }
    target_dir().join("zd-test-builds")
}

/// A directory under [`cache_root`] every build of a kind shares and nothing
/// keys, e.g. NuGet's packages or Swift's module cache; created if missing.
///
/// # Errors
/// When the directory cannot be created.
pub fn shared_dir(name: &str) -> Result<PathBuf, String> {
    let dir = cache_root().join(name);
    fs::create_dir_all(&dir).map_err(at(&dir))?;
    Ok(dir)
}

fn non_empty_variable(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn workspace_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .unwrap_or(manifest)
        .to_path_buf()
}

/// Cargo's target directory: `CARGO_TARGET_DIR` at run time, else at compile
/// time (Cargo hands its own environment to `rustc`), else the workspace's
/// `target`. A relative one is relative to the workspace root, where Cargo
/// is run.
fn target_dir() -> PathBuf {
    let named = non_empty_variable("CARGO_TARGET_DIR").or_else(|| {
        option_env!("CARGO_TARGET_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    });
    match named {
        Some(dir) if dir.is_absolute() => dir,
        Some(dir) => workspace_root().join(dir),
        None => workspace_root().join("target"),
    }
}

/// What a build reads, hashed: the identity of a cache entry.
///
/// Every part is hashed with its kind, its name and its length, so two keys
/// are equal only for the same parts in the same order. A part that cannot be
/// read is kept as the key's error, and [`build_once`] returns it.
#[derive(Clone)]
pub struct Key {
    label: String,
    hash: Sha256,
    error: Option<String>,
}

impl Key {
    /// A key whose entry is named `<label>-<hash>`; `label` is made of ASCII
    /// letters, digits, `-` and `_`.
    #[must_use]
    pub fn new(label: &str) -> Self {
        let error = (label.is_empty()
            || !label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .then(|| format!("the label {label:?} is not made of [A-Za-z0-9_-]"));
        let mut key = Self {
            label: label.to_owned(),
            hash: Sha256::new(),
            error,
        };
        key.part("label", label, label.as_bytes());
        key
    }

    fn part(&mut self, kind: &str, name: &str, value: &[u8]) {
        for piece in [kind.as_bytes(), name.as_bytes(), value] {
            self.hash.update((piece.len() as u64).to_le_bytes());
            self.hash.update(piece);
        }
    }

    fn fail(&mut self, why: String) {
        if self.error.is_none() {
            self.error = Some(why);
        }
    }

    /// A text the build reads or depends on: a generated source, a project
    /// file, the options of a compiler, the name of another entry.
    pub fn text(&mut self, name: &str, value: impl AsRef<[u8]>) -> &mut Self {
        self.part("text", name, value.as_ref());
        self
    }

    /// A file the build reads: its name and its contents. The directory it
    /// is in is not part of the key, so another checkout finds the entry.
    pub fn file(&mut self, path: &Path) -> &mut Self {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        match fs::read(path) {
            Ok(contents) => self.part("file", &name, &contents),
            Err(error) => self.fail(format!("{}: {error}", path.display())),
        }
        self
    }

    /// Every file under `dir`, by its path relative to `dir` and its
    /// contents, in the order of those paths; `bin`, `obj`, `target` and
    /// names starting with `.` are not read.
    pub fn tree(&mut self, dir: &Path) -> &mut Self {
        let mut files = Vec::new();
        if let Err(why) = collect(dir, Path::new(""), &mut files) {
            self.fail(why);
            return self;
        }
        files.sort();
        self.part("tree", "", &(files.len() as u64).to_le_bytes());
        for relative in files {
            let path = dir.join(&relative);
            match fs::read(&path) {
                Ok(contents) => {
                    let name = relative
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("/");
                    self.part("tree-file", &name, &contents);
                }
                Err(error) => self.fail(format!("{}: {error}", path.display())),
            }
        }
        self
    }

    /// [`Key::tree`] for a directory, [`Key::file`] for anything else.
    pub fn path(&mut self, path: &Path) -> &mut Self {
        if path.is_dir() {
            self.tree(path)
        } else {
            self.file(path)
        }
    }

    /// The version text of a tool: what `command` (e.g. `rustc -vV`) writes
    /// to standard output, or to standard error when it writes nothing to
    /// standard output. Named by its program and arguments only.
    pub fn tool(&mut self, command: &mut Command) -> &mut Self {
        let name = describe(command);
        match run(command) {
            Ok(output) => {
                let said = if output.stdout.is_empty() {
                    output.stderr
                } else {
                    output.stdout
                };
                self.part("tool", &name, &said);
            }
            Err(why) => self.fail(why),
        }
        self
    }

    /// A tool by its installation, without starting it: the canonical path
    /// of `program` (looked up on `PATH` when it names no directory), its size
    /// and its modification time. For a tool whose start costs a JVM
    /// (`javac`, `kotlinc`), which eight tests side by side pay in seconds
    /// each (pipeline 8678): another installation is another path, another
    /// file or a file written at another time.
    pub fn program(&mut self, program: &str) -> &mut Self {
        let Some(found) = find_program(program) else {
            self.fail(format!("`{program}` is not on PATH"));
            return self;
        };
        let installed = fs::canonicalize(&found)
            .and_then(|real| fs::metadata(&real).map(|metadata| (real, metadata)));
        match installed {
            Ok((real, metadata)) => {
                let written = metadata
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok())
                    .map_or(0, |since| since.as_nanos());
                let mut identity = metadata.len().to_le_bytes().to_vec();
                identity.extend(written.to_le_bytes());
                self.part("program", &real.to_string_lossy(), &identity);
            }
            Err(error) => self.fail(format!("{}: {error}", found.display())),
        }
        self
    }

    /// The name of the entry: `<label>-<the first 128 bits of the hash>`.
    #[must_use]
    pub fn name(&self) -> String {
        let digest = self.hash.clone().finalize();
        let mut name = self.label.clone();
        name.push('-');
        for byte in digest.iter().take(HEX_DIGITS / 2) {
            name.push_str(&format!("{byte:02x}"));
        }
        name
    }
}

/// `program` itself when it names a directory, else the first file of that
/// name in a directory of `PATH`.
fn find_program(program: &str) -> Option<PathBuf> {
    let named = Path::new(program);
    if named.components().count() > 1 {
        return named.is_file().then(|| named.to_path_buf());
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(program))
        .find(|candidate| candidate.is_file())
}

/// The files under `dir`, relative to the directory the walk started in.
///
/// zerodds-lint: recursion-depth = the depth of the directory tree; a test
/// input is a source directory of this repository.
fn collect(dir: &Path, relative: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let at_dir = dir.join(relative);
    for entry in fs::read_dir(&at_dir).map_err(at(&at_dir))? {
        let entry = entry.map_err(at(&at_dir))?;
        let name = entry.file_name();
        let text = name.to_string_lossy();
        if text.starts_with('.') || NOT_SOURCES.contains(&text.as_ref()) {
            continue;
        }
        let path = relative.join(&name);
        if entry.path().is_dir() {
            collect(dir, &path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Copies what [`Key::tree`] reads of `from` to `to`: every file under
/// `from`, by its path relative to `from`; `bin`, `obj`, `target` and names
/// starting with `.` are left out.
///
/// For a build whose product records the paths of its inputs and must not
/// point into a checkout: a precompiled C++ header that Clang refuses once
/// an input has moved or has another modification time
/// (`crates/lang-rules/tests/cpp_corpus_compiles.rs`, projector arc 39,
/// K2). The copy, made inside a [`build_once`], is an entry nobody writes
/// to again.
///
/// # Errors
/// When `from` cannot be read, a directory under `to` cannot be created or
/// a file cannot be copied.
pub fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    collect(from, Path::new(""), &mut files)?;
    fs::create_dir_all(to).map_err(at(to))?;
    for relative in files {
        let source = from.join(&relative);
        let target = to.join(&relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(at(parent))?;
        }
        fs::copy(&source, &target)
            .map_err(|error| format!("{} -> {}: {error}", source.display(), target.display()))?;
    }
    Ok(())
}

/// The entry of `key`, built by `build` if it is not there yet.
///
/// `build` is handed an empty directory and puts what it builds there; on
/// `Ok` the directory becomes the entry. Processes side by side that ask for
/// the same key run `build` once: the others wait for it on the entry's lock.
/// What `build` returns as an error is returned, and no entry is made.
///
/// # Errors
/// The key's error, the error of `build`, or an error of the cache directory.
pub fn build_once<F>(key: &Key, build: F) -> Result<PathBuf, String>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    build_once_in(&cache_root(), key, build)
}

/// [`build_once`] under `root`.
fn build_once_in<F>(root: &Path, key: &Key, build: F) -> Result<PathBuf, String>
where
    F: FnOnce(&Path) -> Result<(), String>,
{
    if let Some(error) = &key.error {
        return Err(format!("{}: {error}", key.label));
    }
    let name = key.name();
    let entry = root.join(&name);
    if is_complete(&entry) {
        mark_used(&entry);
        return Ok(entry);
    }
    fs::create_dir_all(root).map_err(at(root))?;
    let lock_path = root.join(format!("{name}.lock"));
    let lock = open_lock(&lock_path)?;
    lock.lock().map_err(at(&lock_path))?;
    if is_complete(&entry) {
        mark_used(&entry);
        return Ok(entry);
    }
    // Held the lock: an entry that is there but lacks a file of its build
    // is no entry; it is built again in its place.
    if entry.exists() {
        fs::remove_dir_all(&entry).map_err(at(&entry))?;
    }
    // Held the lock: no other process builds this entry now, so whatever
    // staging directory of it is left was left by a process that died.
    remove_staging(root, &name);
    let staging = Removed(root.join(format!("{name}.tmp-{}", std::process::id())));
    fs::create_dir_all(&staging.0).map_err(at(&staging.0))?;
    build(&staging.0)?;
    list_contents(&staging.0)?;
    if let Err(error) = fs::rename(&staging.0, &entry) {
        // Another process made the entry under a lock file `prune` replaced.
        if !entry.is_dir() {
            return Err(format!(
                "{} -> {}: {error}",
                staging.0.display(),
                entry.display()
            ));
        }
    }
    mark_used(&entry);
    prune(root, &key.label, &name);
    drop(lock);
    Ok(entry)
}

fn open_lock(path: &Path) -> Result<File, String> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(at(path))
}

fn remove_staging(root: &Path, name: &str) {
    let prefix = format!("{name}.tmp-");
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().starts_with(&prefix) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// Writes [`CONTENTS`] into the finished build `dir`: every file under it,
/// by its path relative to `dir`, the entry's own files left out.
fn list_contents(dir: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    files_of(dir, Path::new(""), &mut files)?;
    let mut text = String::new();
    for file in files {
        let line = file.to_string_lossy();
        if line.contains('\n') {
            return Err(format!(
                "{}: a file name with a line break",
                dir.join(&file).display()
            ));
        }
        text.push_str(&line);
        text.push('\n');
    }
    let path = dir.join(CONTENTS);
    fs::write(&path, text).map_err(at(&path))
}

/// Every file and symbolic link under `dir`, relative to the directory the
/// walk started in; [`USED_STAMP`] and [`CONTENTS`] at the top are left out.
///
/// zerodds-lint: recursion-depth = the depth of the directory tree a build
/// wrote into its staging directory.
fn files_of(dir: &Path, relative: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let at_dir = dir.join(relative);
    for entry in fs::read_dir(&at_dir).map_err(at(&at_dir))? {
        let entry = entry.map_err(at(&at_dir))?;
        let name = entry.file_name();
        if relative.as_os_str().is_empty() && (name == USED_STAMP || name == CONTENTS) {
            continue;
        }
        let path = relative.join(&name);
        if entry.file_type().map_err(at(&entry.path()))?.is_dir() {
            files_of(dir, &path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}

/// Whether `entry` is a directory with [`CONTENTS`] and every file listed
/// there.
fn is_complete(entry: &Path) -> bool {
    let Ok(text) = fs::read_to_string(entry.join(CONTENTS)) else {
        return false;
    };
    text.lines()
        .all(|file| fs::symlink_metadata(entry.join(file)).is_ok())
}

fn mark_used(entry: &Path) {
    if let Ok(stamp) = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(entry.join(USED_STAMP))
    {
        let _ = stamp.set_modified(SystemTime::now());
    }
}

fn last_used(entry: &Path) -> Option<SystemTime> {
    fs::metadata(entry.join(USED_STAMP))
        .or_else(|_| fs::metadata(entry))
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Whether `name` is an entry of `label`: `<label>-<32 hex digits>`.
fn is_entry_of(name: &str, label: &str) -> bool {
    name.strip_prefix(label)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|hex| hex.len() == HEX_DIGITS && hex.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Removes the entries of `label` other than `keep` that have not been used
/// for [`UNUSED_DAYS`] days and that nobody builds now.
fn prune(root: &Path, label: &str, keep: &str) {
    let limit = Duration::from_secs(UNUSED_DAYS * 24 * 60 * 60);
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if name == keep || !is_entry_of(&name, label) {
            continue;
        }
        let path = entry.path();
        let unused = last_used(&path)
            .and_then(|used| used.elapsed().ok())
            .is_some_and(|age| age >= limit);
        if !unused {
            continue;
        }
        let lock_path = root.join(format!("{name}.lock"));
        let Ok(lock) = open_lock(&lock_path) else {
            continue;
        };
        if lock.try_lock().is_ok() {
            let _ = fs::remove_dir_all(&path);
            let _ = fs::remove_file(&lock_path);
        }
    }
}

/// A directory removed when this value is dropped: a build's staging
/// directory on an error or a panic of the build (after the rename there is
/// nothing left to remove).
struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A fresh, empty directory under [`std::env::temp_dir`], removed when the
/// value is dropped: for what a test writes and does not keep, a script to
/// run or a file to compile once.
pub struct Scratch {
    path: PathBuf,
}

impl Scratch {
    /// `<temp>/zd-<label>-<pid>-<n>`, `n` counting the scratch directories of
    /// this process.
    ///
    /// # Errors
    /// When the directory cannot be created.
    pub fn new(label: &str) -> Result<Self, String> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "zd-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(at(&path))?;
        Ok(Self { path })
    }

    /// The directory.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// Runs `command` to its end; its output when it exits successfully.
///
/// # Errors
/// When it cannot be started, or exits otherwise: the command, its exit
/// status and both of its streams, because a compiler writes its complaint
/// to either.
pub fn run(command: &mut Command) -> Result<Output, String> {
    let output = command
        .output()
        .map_err(|error| format!("{}: {error}", describe(command)))?;
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!(
            "{} exited with {}\n--- stdout ---\n{}\n--- stderr ---\n{}",
            describe(command),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

/// The program and the arguments of `command`, separated by spaces.
fn describe(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|part| part.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn at(path: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |error| format!("{}: {error}", path.display())
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    #[test]
    fn two_keys_of_the_same_parts_name_the_same_entry_and_another_part_another() {
        let mut a = Key::new("probe");
        a.text("main", "fn main() {}");
        let mut b = Key::new("probe");
        b.text("main", "fn main() {}");
        assert_eq!(a.name(), b.name());
        let mut c = Key::new("probe");
        c.text("main", "fn main() { }");
        assert_ne!(a.name(), c.name());
        // The parts are delimited: moving a byte from the name to the value
        // is another key.
        let mut d = Key::new("probe");
        d.text("mai", "nfn main() {}");
        assert_ne!(a.name(), d.name());
        assert!(is_entry_of(&a.name(), "probe"));
        assert!(!is_entry_of(&a.name(), "prob"));
    }

    #[test]
    fn a_label_that_is_no_directory_name_is_an_error_of_the_key() {
        let key = Key::new("../x");
        let built = build_once(&key, |_| Ok(()));
        assert!(built.is_err_and(|why| why.contains("not made of")));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_of_the_key() {
        let mut key = Key::new("probe");
        key.file(Path::new("/nonexistent/zerodds-test-build-cache/input"));
        let built = build_once(&key, |_| Ok(()));
        assert!(built.is_err_and(|why| why.contains("/nonexistent/")));
    }

    #[test]
    fn a_program_is_keyed_by_its_installation_and_a_missing_one_is_an_error() {
        let mut a = Key::new("probe");
        a.program("sh");
        let mut b = Key::new("probe");
        b.program("sh");
        assert!(a.error.is_none(), "{:?}", a.error);
        assert_eq!(a.name(), b.name());
        let mut missing = Key::new("probe");
        missing.program("zerodds-no-such-program");
        assert!(missing.error.is_some_and(|why| why.contains("not on PATH")));
    }

    /// Eight threads, each with a lock file of its own as eight processes
    /// would have, ask for one key at the same moment: one builds, the
    /// others get its entry.
    #[test]
    fn askers_side_by_side_wait_for_one_build() {
        let root = Scratch::new("test-build-cache-once").expect("a scratch directory");
        let mut key = Key::new("probe");
        key.text("main", "one build");
        let builds = AtomicUsize::new(0);
        let start = Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    start.wait();
                    let entry = build_once_in(root.path(), &key, |dir| {
                        builds.fetch_add(1, Ordering::SeqCst);
                        fs::write(dir.join("out"), "built").map_err(|e| e.to_string())
                    })
                    .expect("the build");
                    assert_eq!(
                        fs::read_to_string(entry.join("out")).ok().as_deref(),
                        Some("built")
                    );
                });
            }
        });
        assert_eq!(builds.load(Ordering::SeqCst), 1);
        // And the next asker builds nothing.
        build_once_in(root.path(), &key, |_| panic!("built twice")).expect("the entry");
    }

    /// A build that fails leaves neither an entry nor its staging directory,
    /// and the next asker builds again.
    #[test]
    fn a_failed_build_leaves_nothing_and_is_built_again() {
        let root = Scratch::new("test-build-cache-failed").expect("a scratch directory");
        let mut key = Key::new("probe");
        key.text("main", "fails first");
        let failed = build_once_in(root.path(), &key, |dir| {
            fs::write(dir.join("half"), "written").map_err(|e| e.to_string())?;
            Err("the compiler said no".to_string())
        });
        assert_eq!(failed, Err("the compiler said no".to_string()));
        assert!(!root.path().join(key.name()).exists());
        let left: Vec<_> = fs::read_dir(root.path())
            .expect("the root")
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".tmp-"))
            .collect();
        assert!(left.is_empty(), "{left:?}");
        let entry = build_once_in(root.path(), &key, |_| Ok(())).expect("the second build");
        assert!(entry.is_dir());
    }

    /// An entry that lacks a file of its build, as the weekly coverage job
    /// on GitHub restored them from its cache, is built again, and so is an
    /// entry without `.contents`; a complete one is taken as it is.
    #[test]
    fn an_entry_that_lacks_a_file_of_its_build_is_built_again() {
        let root = Scratch::new("test-build-cache-incomplete").expect("a scratch directory");
        let mut key = Key::new("probe");
        key.text("main", "two files");
        let builds = AtomicUsize::new(0);
        let build = |dir: &Path| {
            builds.fetch_add(1, Ordering::SeqCst);
            fs::create_dir_all(dir.join("sub")).map_err(|e| e.to_string())?;
            fs::write(dir.join("zd_prelude.hpp"), "prelude").map_err(|e| e.to_string())?;
            fs::write(dir.join("sub/lib.rlib"), "rlib").map_err(|e| e.to_string())
        };
        let entry = build_once_in(root.path(), &key, build).expect("the first build");
        let listed = fs::read_to_string(entry.join(CONTENTS)).expect("the list");
        let mut listed: Vec<_> = listed.lines().map(str::to_owned).collect();
        listed.sort();
        let nested = Path::new("sub")
            .join("lib.rlib")
            .to_string_lossy()
            .into_owned();
        assert_eq!(listed, [nested, "zd_prelude.hpp".to_owned()]);
        build_once_in(root.path(), &key, build).expect("taken");
        assert_eq!(
            builds.load(Ordering::SeqCst),
            1,
            "a complete entry is taken"
        );

        fs::remove_file(entry.join("sub/lib.rlib")).expect("a file removed");
        let again = build_once_in(root.path(), &key, build).expect("built again");
        assert_eq!(again, entry);
        assert_eq!(builds.load(Ordering::SeqCst), 2);
        assert!(entry.join("sub/lib.rlib").is_file());

        fs::remove_file(entry.join(CONTENTS)).expect("the list removed");
        build_once_in(root.path(), &key, build).expect("built again");
        assert_eq!(builds.load(Ordering::SeqCst), 3, "no list, no entry");
        assert!(is_complete(&entry));
    }

    /// `copy_tree` copies the files `Key::tree` reads, by their relative
    /// paths, and leaves out what it does not read.
    #[test]
    fn a_copied_tree_holds_what_the_key_of_the_tree_reads() {
        let from = Scratch::new("test-build-cache-copy-from").expect("a scratch directory");
        let to = Scratch::new("test-build-cache-copy-to").expect("a scratch directory");
        for (path, text) in [
            ("a.hpp", "a"),
            ("dds/rpc/b.hpp", "b"),
            (".hidden", "h"),
            ("target/built", "t"),
        ] {
            let file = from.path().join(path);
            fs::create_dir_all(file.parent().expect("a parent")).expect("a directory");
            fs::write(&file, text).expect("a file");
        }
        let into = to.path().join("include");
        copy_tree(from.path(), &into).expect("the copy");
        assert_eq!(
            fs::read_to_string(into.join("a.hpp")).ok().as_deref(),
            Some("a")
        );
        assert_eq!(
            fs::read_to_string(into.join("dds/rpc/b.hpp"))
                .ok()
                .as_deref(),
            Some("b")
        );
        assert!(!into.join(".hidden").exists());
        assert!(!into.join("target").exists());
        let mut original = Key::new("probe");
        original.tree(from.path());
        let mut copied = Key::new("probe");
        copied.tree(&into);
        assert_eq!(original.name(), copied.name());
    }

    /// A new entry of a label removes the entries of that label unused for
    /// `UNUSED_DAYS` days, and keeps those of another label and the recent.
    #[test]
    fn a_new_entry_removes_the_long_unused_ones_of_its_label() {
        let root = Scratch::new("test-build-cache-prune").expect("a scratch directory");
        let entry_of = |label: &str, text: &str| {
            let mut key = Key::new(label);
            key.text("main", text);
            build_once_in(root.path(), &key, |_| Ok(())).expect("a build")
        };
        let old = entry_of("probe", "old");
        let recent = entry_of("probe", "recent");
        let other = entry_of("other", "old");
        let long_ago = SystemTime::now() - Duration::from_secs((UNUSED_DAYS + 1) * 24 * 60 * 60);
        for unused in [&old, &other] {
            let stamp = OpenOptions::new()
                .write(true)
                .open(unused.join(USED_STAMP))
                .expect("the stamp");
            stamp.set_modified(long_ago).expect("an old stamp");
        }
        let new = entry_of("probe", "new");
        assert!(new.is_dir());
        assert!(!old.exists(), "unused for {UNUSED_DAYS} days and more");
        assert!(recent.is_dir());
        assert!(other.is_dir(), "another label");
    }
}
