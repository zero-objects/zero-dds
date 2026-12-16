// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 ZeroDDS Contributors

//! An Apache ActiveMQ Artemis broker of one test alone: an instance in a
//! directory of its own under the temporary directory, its journal and
//! paging data in a directory of their own (in `/dev/shm` when it is a
//! directory, else under the temporary directory), with one acceptor on a
//! free port for all protocols and the anycast queues the test names. It
//! starts with the test and stops with it. The user `guest`/`guest` may
//! connect; anonymous connections are admitted.
//!
//! The instance is a copy of a template: `artemis create` runs once per
//! release archive, `ARTEMIS_HOME` and options, into an entry of
//! `zerodds-test-build-cache` (`ZERODDS_TEST_BUILD_CACHE`, else
//! `$CARGO_TARGET_DIR/zd-test-builds`), which test processes side by side
//! share under a file lock. `artemis create` starts a JVM of its own; a test
//! that finds the template copies it and rewrites in the copy what
//! `artemis create` wrote of the template's own paths, port and queues
//! (see [`instantiate`]).
//!
//! The broker is the release archive under `ARTEMIS_HOME`, else
//! `/opt/artemis`, where `tests/integration/provision.sh artemis` puts it;
//! it runs on the `java` of the PATH. A missing broker fails the test.

#![allow(dead_code)]

#[path = "../../../amqp-0-9-1/tests/support/child_lines.rs"]
mod child_lines;

use std::fs;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use child_lines::child_lines;
use zerodds_test_build_cache::{Key, build_once};

/// How long the broker's start may take.
const STARTUP: Duration = Duration::from_secs(60);

/// The acceptor port the template is created with; [`instantiate`]
/// replaces it with the test's port.
const TEMPLATE_PORT: u16 = 61616;

/// The options of `artemis create` every instance shares. The instance
/// and data directories, the port and the queues are a test's own and are
/// not among them.
const CREATE_OPTIONS: &[&str] = &[
    "--silent",
    "--force",
    "--user",
    "guest",
    "--password",
    "guest",
    "--allow-anonymous",
    "--no-web",
    "--no-autotune",
    "--nio",
    "--no-amqp-acceptor",
    "--no-hornetq-acceptor",
    "--no-mqtt-acceptor",
    "--no-stomp-acceptor",
    "--host",
    "127.0.0.1",
];

/// The file in a template entry that names the instance and data
/// directories `artemis create` was given, one per line.
const TEMPLATE_PATHS: &str = "created-with-paths";

/// A running Artemis broker.
pub struct ArtemisBroker {
    child: Option<Child>,
    /// The port of its acceptor (AMQP among the protocols).
    pub port: u16,
    dir: PathBuf,
    data: PathBuf,
}

fn free_port() -> u16 {
    zerodds_test_domains::free_tcp_port()
}

/// Where an instance keeps its data: `/dev/shm` when it is a directory,
/// else the temporary directory. The instance itself does not go there:
/// its `bin/artemis` is a program, and a Docker container mounts
/// `/dev/shm` `noexec` (the integration jobs of the CI runner host:
/// `artemis run` ended in EACCES, pipeline 10093, job 239792).
fn data_base() -> PathBuf {
    let shm = Path::new("/dev/shm");
    if shm.is_dir() {
        return shm.to_path_buf();
    }
    std::env::temp_dir()
}

/// The release archive: `ARTEMIS_HOME`, else `/opt/artemis`.
fn artemis_home() -> PathBuf {
    let home = std::env::var_os("ARTEMIS_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/opt/artemis"));
    let program = home.join("bin").join("artemis");
    assert!(
        program.is_file(),
        "{} is missing (tests/integration/provision.sh artemis)",
        program.display()
    );
    home
}

/// The template instance of the release archive at `home`, created by
/// `artemis create` when no test made it before.
///
/// The entry holds `instance/` (the output of `artemis create`), `data/`
/// (the data directory it was given, empty) and [`TEMPLATE_PATHS`]. Its key
/// is the canonical `home`, which `artemis create` writes into
/// `etc/artemis.profile`, the names of the archive's `lib/*.jar`, which
/// carry the release, and the options.
fn template(home: &Path) -> PathBuf {
    let home = fs::canonicalize(home).unwrap_or_else(|e| panic!("{}: {e}", home.display()));
    let lib = home.join("lib");
    let mut jars: Vec<String> = fs::read_dir(&lib)
        .unwrap_or_else(|e| panic!("{}: {e}", lib.display()))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    jars.sort();
    let mut key = Key::new("artemis-instance");
    key.text("artemis-home", home.to_string_lossy().as_bytes())
        .text("lib", jars.join("\n"))
        .text("create-options", CREATE_OPTIONS.join("\n"))
        .text("template-port", TEMPLATE_PORT.to_string());
    build_once(&key, |staging| {
        // `artemis create` writes the canonical form of the instance and
        // data paths (File.getCanonicalPath) and the absolute form (the
        // `file:` URI of etc/ in bootstrap.xml, the data directory in
        // broker.xml as given); with a canonical path both are the same
        // text, which `instantiate` then replaces.
        let staging =
            fs::canonicalize(staging).map_err(|e| format!("{}: {e}", staging.display()))?;
        let instance = staging.join("instance");
        let data = staging.join("data");
        let created = Command::new(home.join("bin").join("artemis"))
            .arg("create")
            .arg(&instance)
            .arg("--data")
            .arg(&data)
            .args(CREATE_OPTIONS)
            .args(["--default-port", &TEMPLATE_PORT.to_string()])
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("artemis create (java on the PATH): {e}"))?;
        if !created.status.success() {
            return Err(format!(
                "artemis create failed:\n{}\n{}",
                String::from_utf8_lossy(&created.stdout),
                String::from_utf8_lossy(&created.stderr)
            ));
        }
        fs::write(
            staging.join(TEMPLATE_PATHS),
            format!("{}\n{}\n", instance.display(), data.display()),
        )
        .map_err(|e| format!("{TEMPLATE_PATHS}: {e}"))
    })
    .unwrap_or_else(|e| panic!("the Artemis template: {e}"))
}

/// Copies the directory tree `from` to `to`; [`fs::copy`] keeps the mode,
/// so `bin/artemis` stays executable.
///
/// zerodds-lint: recursion-depth = the depth of the instance tree
/// `artemis create` writes (`bin/`, `etc/`, `lib/`, `log/`, `tmp/`).
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
    for entry in fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e}", from.display())) {
        let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", from.display()));
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap_or_else(|e| {
                panic!("{} -> {}: {e}", entry.path().display(), target.display())
            });
        }
    }
}

/// The regular files under `dir`.
///
/// zerodds-lint: recursion-depth = as [`copy_tree`].
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .path();
        if path.is_dir() {
            files_under(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// The `<address>` element `artemis create --queues` writes for a queue
/// (`Create.applyAddressesAndQueues` of Artemis 2.44.0): `name` or
/// `name:routing-type`, anycast when no routing type is named.
fn address_element(queue: &str) -> String {
    let (name, routing) = queue
        .split_once(':')
        .map_or((queue.trim(), "anycast"), |(name, routing)| {
            (name.trim(), routing.trim())
        });
    format!(
        "         <address name=\"{name}\">\n            <{routing}>\n               <queue name=\"{name}\" />\n            </{routing}>\n         </address>\n"
    )
}

/// Makes the instance `dir` with its data in `data` from `template`.
///
/// What `artemis create` writes of the instance, checked against the
/// templates of Artemis 2.44.0 (`artemis-cli`,
/// `org/apache/activemq/artemis/cli/commands/`):
/// - the instance path: `etc/artemis.profile` and
///   `etc/artemis-utility.profile` (`ARTEMIS_INSTANCE`, `ARTEMIS_OOME_DUMP`
///   under `log/`), `bin/artemis` (`ARTEMIS_INSTANCE_ETC`) and
///   `etc/bootstrap.xml` (the `file:` URI of `etc/broker.xml`);
/// - the data path: the two profiles (`ARTEMIS_DATA_DIR`) and
///   `etc/broker.xml` (the paging, bindings, journal and large-messages
///   directories);
/// - the port: the acceptor `artemis` in `etc/broker.xml` (the connector
///   that also names it is written for a clustered broker only);
/// - the queues: one `<address>` each at the end of `<addresses>` in
///   `etc/broker.xml`.
///
/// Both paths are replaced in every file of the copy, and no file may name
/// the template's directory afterwards; the port and the end of
/// `<addresses>` must be found once each. A release that writes them
/// otherwise fails here instead of starting a broker on the template's
/// paths.
fn instantiate(template: &Path, dir: &Path, data: &Path, port: u16, queues: &[&str]) {
    let paths_file = template.join(TEMPLATE_PATHS);
    let paths =
        fs::read_to_string(&paths_file).unwrap_or_else(|e| panic!("{}: {e}", paths_file.display()));
    let mut lines = paths.lines();
    let (Some(from_instance), Some(from_data)) = (lines.next(), lines.next()) else {
        panic!(
            "{} names no instance and data path:\n{paths}",
            paths_file.display()
        );
    };
    let from_root = Path::new(from_instance)
        .parent()
        .unwrap_or_else(|| panic!("{from_instance} has no parent"))
        .to_string_lossy()
        .into_owned();
    copy_tree(&template.join("instance"), dir);
    fs::create_dir_all(data).unwrap_or_else(|e| panic!("{}: {e}", data.display()));
    let to_instance = dir.to_string_lossy();
    let to_data = data.to_string_lossy();
    // The instance path also goes into the `file:` URI of bootstrap.xml
    // unescaped, which is right only for characters a URI keeps as they are.
    assert!(
        to_instance
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)),
        "the instance path {to_instance} has a character the file: URI of bootstrap.xml escapes"
    );
    let mut files = Vec::new();
    files_under(dir, &mut files);
    for file in &files {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };
        let rewritten = text
            .replace(from_instance, &to_instance)
            .replace(from_data, &to_data);
        assert!(
            !rewritten.contains(&from_root),
            "{} still names the template directory {from_root} after the rewrite:\n{rewritten}",
            file.display()
        );
        if rewritten != text {
            fs::write(file, rewritten).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        }
    }
    let broker_xml = dir.join("etc").join("broker.xml");
    let xml =
        fs::read_to_string(&broker_xml).unwrap_or_else(|e| panic!("{}: {e}", broker_xml.display()));
    let acceptor = format!("tcp://127.0.0.1:{TEMPLATE_PORT}?");
    assert_eq!(
        xml.matches(&acceptor).count(),
        1,
        "{} names {acceptor} not once:\n{xml}",
        broker_xml.display()
    );
    let mut xml = xml.replace(&acceptor, &format!("tcp://127.0.0.1:{port}?"));
    assert_eq!(
        xml.matches("</addresses>").count(),
        1,
        "{} has not one </addresses>:\n{xml}",
        broker_xml.display()
    );
    let end = xml.find("</addresses>").unwrap_or_default();
    let line_start = xml[..end].rfind('\n').map_or(0, |i| i + 1);
    let addresses: String = queues.iter().map(|q| address_element(q)).collect();
    xml.insert_str(line_start, &addresses);
    fs::write(&broker_xml, xml).unwrap_or_else(|e| panic!("{}: {e}", broker_xml.display()));
}

impl ArtemisBroker {
    /// Makes an instance with the anycast `queues`, starts it and waits
    /// until the broker reports that it is active.
    ///
    /// # Panics
    /// When the archive or `java` is missing, or when the instance is not
    /// created or the broker is not active within 60 s; the panic carries
    /// the broker's output.
    pub fn start(queues: &[&str]) -> Self {
        Self::start_configured(queues, |_| {})
    }

    /// [`Self::start`], with `configure` run on the instance directory
    /// after it is made and before the broker starts: a test that needs
    /// another acceptor or login module edits `etc/` there.
    ///
    /// # Panics
    /// As [`Self::start`].
    pub fn start_configured(queues: &[&str], configure: impl FnOnce(&Path)) -> Self {
        let template = template(&artemis_home());
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("zerodds-artemis-{}-{n}", std::process::id());
        let dir = std::env::temp_dir().join(&name);
        let data = data_base().join(format!("{name}-data"));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&data);
        let port = free_port();
        instantiate(&template, &dir, &data, port, queues);
        configure(&dir);
        let mut broker = Self {
            child: None,
            port,
            dir,
            data,
        };
        broker.run();
        broker
    }

    /// Runs the instance and waits until the broker reports that it is
    /// active.
    fn run(&mut self) {
        let mut child = Command::new(self.dir.join("bin").join("artemis"))
            .arg("run")
            // A group of its own: the stop below ends the JVM the script
            // starts.
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("artemis run");
        let rx = child_lines(&mut child);
        self.child = Some(child);
        let deadline = Instant::now() + STARTUP;
        let mut seen = Vec::new();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match rx.recv_timeout(left) {
                // AMQ221007: "Server is now active" (older releases: "live").
                Ok(line) => {
                    let up = line.contains("AMQ221007");
                    seen.push(line);
                    if up {
                        break;
                    }
                }
                Err(_) => panic!(
                    "Artemis did not report that it is active within {STARTUP:?}:\n{}",
                    seen.join("\n")
                ),
            }
        }
        // Keep draining the broker's output so that it never blocks on a
        // full pipe.
        std::thread::spawn(move || for _ in rx {});
    }

    /// Stops the broker (every connection ends without a close) and runs
    /// the same instance again on the same port.
    pub fn restart(&mut self) {
        self.kill();
        self.run();
    }

    fn kill(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// `127.0.0.1:<port>`.
    #[must_use]
    pub fn addr(&self) -> String {
        format!("127.0.0.1:{}", self.port)
    }
}

impl Drop for ArtemisBroker {
    fn drop(&mut self) {
        self.kill();
        let _ = fs::remove_dir_all(&self.dir);
        let _ = fs::remove_dir_all(&self.data);
    }
}
