//! One preview server for every editor of a garden.
//!
//! `lsg preview` connects to the garden's shared preview server through a Unix socket,
//! starting the server when none answers, and then passes lines both ways: each line of
//! its standard input names a file an editor saved, and each line from the server is a
//! message for stderr.
//!
//! The server is found and started by the rules of the shared `lsg lsp`
//! (`openspec/changes/share-lsg-lsp-between-editors`): the socket folder is
//! `$XDG_RUNTIME_DIR/lsg/`, or `lsg-<uid>/` in the system's temporary folder, and the key is
//! the FNV-1a hash of the garden root's real path and the real path of the running `lsg`.
//! The preview's socket is `lsg-<version>-<key>.preview`, beside the language server's
//! `lsg-<version>-<key>.sock`. Before anything else the client sends one line naming the
//! root and the executable, and the server answers `ok ADDRESS`, or `other` when it serves
//! another garden after a hash collision.

// Windows always serves alone, so only the tests use the shared parts there.
#![cfg_attr(not(unix), allow(dead_code))]

use std::io::{self, Read};
use std::path::Path;
use std::time::Duration;

/// How long the shared server waits after its last session ends before it exits, unless
/// [`IDLE_EXIT_VARIABLE`] names another number of seconds.
const IDLE_EXIT: Duration = Duration::from_secs(60);

/// The variable that sets [`IDLE_EXIT`] in seconds, so a test waits a second, not a minute.
pub const IDLE_EXIT_VARIABLE: &str = "LSG_PREVIEW_IDLE_EXIT_SECONDS";

/// How long a client waits for a server it started to listen, and how long a new server waits
/// for its first session.
const START_WAIT: Duration = Duration::from_secs(10);

/// How long a client waits for a server's answer to its first line, so a server that has
/// stopped answering cannot hold every new editor.
const ANSWER_WAIT: Duration = Duration::from_secs(5);

/// How long the server waits for a session to take a message before it forgets the session,
/// so an editor that stopped reading, such as one suspended with Ctrl-Z, holds no other.
const SEND_WAIT: Duration = Duration::from_secs(1);

/// The 64-bit FNV-1a hash of `parts`, each followed by a zero byte, which every process and
/// every Rust version computes the same way.
fn fnv1a(parts: &[&[u8]]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for byte in part.iter().chain([&0]) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    hash
}

/// The preview socket's file name for a garden root and an executable, both with symbolic
/// links resolved.
fn socket_name(root: &Path, executable: &Path) -> String {
    let key = fnv1a(&[
        root.as_os_str().as_encoded_bytes(),
        executable.as_os_str().as_encoded_bytes(),
    ]);
    format!("lsg-{}-{key:016x}.preview", env!("CARGO_PKG_VERSION"))
}

/// How long the server waits after its last session ends.
fn idle_exit() -> Duration {
    std::env::var(IDLE_EXIT_VARIABLE)
        .ok()
        .and_then(|seconds| seconds.trim().parse::<f64>().ok())
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map_or(IDLE_EXIT, Duration::from_secs_f64)
}

/// Read one line, a byte at a time, so nothing after it is taken from the stream.
fn read_line(stream: &mut impl Read) -> io::Result<String> {
    let mut line = Vec::new();
    let mut byte = [0u8];
    loop {
        if stream.read(&mut byte)? == 0 || byte[0] == b'\n' {
            break;
        }
        line.push(byte[0]);
        if line.len() > 64 * 1024 {
            return Err(io::Error::other("the line is too long"));
        }
    }
    Ok(String::from_utf8_lossy(&line).into_owned())
}

#[cfg(unix)]
pub use unix::{Joined, join, serve_garden};

#[cfg(unix)]
mod unix {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufRead, BufReader, IsTerminal, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::{Duration, Instant};

    use super::{ANSWER_WAIT, SEND_WAIT, START_WAIT, idle_exit, read_line, socket_name};
    use crate::cli::{Failure, Response};
    use crate::preview::{Log, failure};

    /// The folder that holds the sockets, created with mode `0700` when missing. Refuses a
    /// folder another user owns or others can open.
    fn socket_folder() -> io::Result<PathBuf> {
        // SAFETY: getuid has no preconditions and cannot fail.
        let uid = unsafe { libc::getuid() };
        let folder = match std::env::var_os("XDG_RUNTIME_DIR").filter(|value| !value.is_empty()) {
            Some(runtime) => PathBuf::from(runtime).join("lsg"),
            None => std::env::temp_dir().join(format!("lsg-{uid}")),
        };
        match fs::DirBuilder::new().mode(0o700).create(&folder) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        let metadata = fs::symlink_metadata(&folder)?;
        if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o077 != 0 {
            return Err(io::Error::other(format!(
                "{} must be a folder that only its user can open",
                folder.display()
            )));
        }
        Ok(folder)
    }

    /// The running `lsg`, with symbolic links resolved.
    fn executable() -> io::Result<PathBuf> {
        std::env::current_exe()?.canonicalize()
    }

    /// The preview socket of the garden at `root` for this executable.
    fn socket_path(root: &Path) -> io::Result<PathBuf> {
        Ok(socket_folder()?.join(socket_name(root, &executable()?)))
    }

    /// An exclusive lock on the file beside the socket, held until it drops and closes the
    /// file.
    struct Lock {
        _file: File,
    }

    impl Lock {
        fn take(socket: &Path) -> io::Result<Self> {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .mode(0o600)
                .open(socket.with_extension("preview.lock"))?;
            // SAFETY: the descriptor is open for as long as `file` lives.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { _file: file })
        }
    }

    /// A session with the garden's shared server: the socket and the address it serves.
    struct Session {
        stream: UnixStream,
        address: String,
    }

    /// Connect to the server at `socket` and agree that it serves `root`. Answers `None`
    /// when it serves another garden.
    fn connect(socket: &Path, root: &Path) -> io::Result<Option<Session>> {
        let mut stream = UnixStream::connect(socket)?;
        let line = serde_json::json!({ "root": root, "executable": executable()? }).to_string();
        stream.write_all(format!("{line}\n").as_bytes())?;
        stream.set_read_timeout(Some(ANSWER_WAIT))?;
        let answer = read_line(&mut stream)?;
        stream.set_read_timeout(None)?;
        // A server that is exiting closes the connection without an answer.
        if answer.is_empty() {
            return Err(io::Error::other("the server closed the connection"));
        }
        Ok(answer.strip_prefix("ok ").map(|address| Session {
            address: address.to_owned(),
            stream,
        }))
    }

    /// Start the shared server of the garden at `root` in a session of its own, so it
    /// outlives this process and its editor.
    fn start(root: &Path) -> io::Result<Child> {
        let mut command = Command::new(std::env::current_exe()?);
        command
            .args(["preview", "--serve-garden"])
            .arg(root)
            // The server can outlive the editor, so it keeps no folder of the editor's busy.
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: setsid is safe to call between fork and exec; it only makes the child lead
        // a new session.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        command.spawn()
    }

    /// Connect to the garden's server, starting it under the lock when none answers.
    fn connect_or_start(socket: &Path, root: &Path) -> Result<Option<Session>, String> {
        if let Ok(found) = connect(socket, root) {
            return Ok(found);
        }
        let _lock = Lock::take(socket)
            .map_err(|error| format!("cannot lock {}: {error}", socket.display()))?;
        // Another client may have started the server while this one waited for the lock.
        if let Ok(found) = connect(socket, root) {
            return Ok(found);
        }
        // A socket file that no server answers was left by a server that ended without
        // removing it.
        match fs::remove_file(socket) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(format!("cannot remove {}: {error}", socket.display()));
            }
            _ => {}
        }
        let mut child =
            start(root).map_err(|error| format!("cannot start the shared server: {error}"))?;
        let started = Instant::now();
        loop {
            match connect(socket, root) {
                Ok(found) => {
                    // Reap the server if it ends before this client does.
                    std::thread::spawn(move || child.wait());
                    return Ok(found);
                }
                Err(error) => {
                    if let Ok(Some(status)) = child.try_wait() {
                        return Err(format!("the shared server stopped at once ({status})"));
                    }
                    if started.elapsed() >= START_WAIT {
                        return Err(format!(
                            "the shared server did not listen at {} within {} seconds: {error}",
                            socket.display(),
                            START_WAIT.as_secs()
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
    }

    /// What [`join`] did.
    pub enum Joined {
        /// The session ran and ended.
        Ended(Result<Response, Failure>),
        /// Sharing was not possible, for this reason; serve alone.
        Alone(String),
    }

    /// Use the garden's shared server for this editor: print its address, pass standard
    /// input's lines to it, and print its lines on stderr until it closes the session.
    pub fn join(root: &Path) -> Joined {
        let socket = match socket_path(root) {
            Ok(socket) => socket,
            Err(error) => return Joined::Alone(error.to_string()),
        };
        let session = match connect_or_start(&socket, root) {
            Ok(Some(session)) => session,
            Ok(None) => {
                return Joined::Alone(format!(
                    "the server at {} serves another garden",
                    socket.display()
                ));
            }
            Err(reason) => return Joined::Alone(reason),
        };
        println!("{}", session.address);
        let _ = io::stdout().flush();
        let Ok(mut up) = session.stream.try_clone() else {
            return Joined::Ended(Err(failure(
                "cannot use the shared preview's socket".to_owned(),
                1,
            )));
        };
        // An editor that ends this process's standard input has gone, even when it could not
        // stop the process, as after a crash, so the session ends with it. A terminal's input
        // ends only that thread, and the session lasts until the person stops the process.
        let editor_left = Arc::new(AtomicBool::new(false));
        {
            let editor_left = Arc::clone(&editor_left);
            std::thread::spawn(move || {
                for line in io::stdin().lock().lines() {
                    let Ok(line) = line else { break };
                    if up.write_all(format!("{line}\n").as_bytes()).is_err() {
                        return;
                    }
                }
                if !io::stdin().is_terminal() {
                    editor_left.store(true, Ordering::SeqCst);
                    let _ = up.shutdown(std::net::Shutdown::Both);
                }
            });
        }
        let mut last = String::new();
        for line in BufReader::new(session.stream).lines() {
            let Ok(line) = line else { break };
            eprintln!("{line}");
            last = line;
        }
        if editor_left.load(Ordering::SeqCst) {
            return Joined::Ended(Ok(String::new().into()));
        }
        Joined::Ended(Err(failure(
            match last.strip_prefix("lsg preview: ") {
                Some(reason) => format!("the shared preview stopped: {reason}"),
                None => "the shared preview stopped".to_owned(),
            },
            1,
        )))
    }

    /// How many editors a shared server serves, and whether it can still be reached.
    struct Lifetime {
        sessions: usize,
        /// The socket file was removed or now belongs to another server.
        orphaned: bool,
        /// The server has decided to exit and takes no more sessions.
        exiting: bool,
        /// A session has connected since the server started.
        served: bool,
    }

    /// Run the shared preview server of the garden at `root`: listen on its socket and on a
    /// port, serve every client that connects, and exit once no session has been connected
    /// for the idle time.
    pub fn serve_garden(root: &Path) -> Result<Response, Failure> {
        let root = root.canonicalize().map_err(|error| {
            failure(
                format!("cannot read the garden at {}: {error}", root.display()),
                1,
            )
        })?;
        let socket = socket_path(&root).map_err(|error| failure(error.to_string(), 1))?;
        let listener = UnixListener::bind(&socket).map_err(|error| {
            failure(format!("cannot listen at {}: {error}", socket.display()), 1)
        })?;
        let _ = fs::set_permissions(&socket, fs::Permissions::from_mode(0o600));
        let ours = identity(&socket);
        let _bound = Bound {
            socket: &socket,
            ours,
        };
        let still_ours = {
            let socket = socket.clone();
            move || identity(&socket) == ours
        };
        let tcp = crate::preview::listen(0)?;
        let address = format!(
            "http://{}/",
            tcp.local_addr().map_err(|error| failure(
                format!("cannot read the server's address: {error}"),
                1
            ))?
        );
        let executable = executable().ok();
        let log = Log::default();
        let lifetime = Arc::new((
            Mutex::new(Lifetime {
                sessions: 0,
                orphaned: false,
                exiting: false,
                served: false,
            }),
            Condvar::new(),
        ));
        let preview = crate::preview::Preview::start(&root, tcp, log.clone())?;
        let saved = preview.saved();
        {
            let root = root.clone();
            let log = log.clone();
            let lifetime = Arc::clone(&lifetime);
            std::thread::spawn(move || {
                for (id, stream) in listener.incoming().flatten().enumerate() {
                    let root = root.clone();
                    let executable = executable.clone();
                    let address = address.clone();
                    let log = log.clone();
                    let lifetime = Arc::clone(&lifetime);
                    let saved = saved.clone();
                    std::thread::spawn(move || {
                        let mut stream = stream;
                        let Ok(line) = read_line(&mut stream) else {
                            return;
                        };
                        let asked: serde_json::Value =
                            serde_json::from_str(&line).unwrap_or_default();
                        let same = asked["root"].as_str() == root.to_str()
                            && asked["executable"].as_str()
                                == executable.as_deref().and_then(Path::to_str);
                        if !same {
                            let _ = stream.write_all(b"other\n");
                            return;
                        }
                        let (state, condvar) = &*lifetime;
                        {
                            let mut state = state.lock().expect("lifetime lock");
                            if state.exiting {
                                return;
                            }
                            state.sessions += 1;
                            state.served = true;
                        }
                        condvar.notify_all();
                        let end_session = || {
                            state.lock().expect("lifetime lock").sessions -= 1;
                            condvar.notify_all();
                        };
                        let answered = stream
                            .write_all(format!("ok {address}\n").as_bytes())
                            .and_then(|()| stream.try_clone());
                        let Ok(writer) = answered.and_then(|writer| {
                            writer.set_write_timeout(Some(SEND_WAIT))?;
                            Ok(writer)
                        }) else {
                            end_session();
                            return;
                        };
                        log.add(id, Box::new(writer));
                        for line in BufReader::new(stream).lines() {
                            let Ok(line) = line else { break };
                            let line = line.trim();
                            if !line.is_empty() {
                                saved(PathBuf::from(line));
                            }
                        }
                        log.remove(id);
                        end_session();
                    });
                }
            });
        }
        {
            // Look at the socket file every second, so a server whose socket was removed
            // stops once its sessions end.
            let lifetime = Arc::clone(&lifetime);
            std::thread::spawn(move || {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    if !still_ours() {
                        let (state, condvar) = &*lifetime;
                        state.lock().expect("lifetime lock").orphaned = true;
                        condvar.notify_all();
                        return;
                    }
                }
            });
        }
        {
            let socket = socket.clone();
            let lifetime = Arc::clone(&lifetime);
            std::thread::spawn(move || {
                wait_until_unused(&lifetime, idle_exit());
                if identity(&socket) == ours {
                    let _ = fs::remove_file(&socket);
                }
                std::process::exit(0);
            });
        }
        let result = preview.run();
        if let Err(error) = &result {
            log.line(&format!("lsg preview: {}", error.message));
        }
        result
    }

    /// The device and inode of the file at `path`, which tell one socket file from another.
    fn identity(path: &Path) -> Option<(u64, u64)> {
        fs::symlink_metadata(path)
            .ok()
            .map(|metadata| (metadata.dev(), metadata.ino()))
    }

    /// Removes the server's socket when the server returns, also after a failed start, unless
    /// the file now belongs to another server.
    struct Bound<'s> {
        socket: &'s Path,
        ours: Option<(u64, u64)>,
    }

    impl Drop for Bound<'_> {
        fn drop(&mut self) {
            if identity(self.socket) == self.ours {
                let _ = fs::remove_file(self.socket);
            }
        }
    }

    /// Return once no session has been connected for `idle`, or at once when the socket is
    /// no longer this server's and no session is connected, refusing sessions from then on.
    fn wait_until_unused(lifetime: &(Mutex<Lifetime>, Condvar), idle: Duration) {
        let (state, condvar) = lifetime;
        let mut state = state.lock().expect("lifetime lock");
        loop {
            while state.sessions > 0 {
                state = condvar.wait(state).expect("lifetime lock");
            }
            if state.orphaned {
                state.exiting = true;
                return;
            }
            // The client that started the server connects within its start wait, however
            // short the idle wait is. A session that comes and goes meanwhile starts the
            // wait again.
            let served = state.served;
            let wait = if served { idle } else { idle.max(START_WAIT) };
            let (next, timeout) = condvar
                .wait_timeout_while(state, wait, |state| {
                    state.sessions == 0 && !state.orphaned && state.served == served
                })
                .expect("lifetime lock");
            state = next;
            if timeout.timed_out() {
                state.exiting = true;
                return;
            }
        }
    }

    impl Log {
        /// Send `writer` the latest messages, then each later one, as session `id`.
        fn add(&self, id: usize, mut writer: Box<dyn Write + Send>) {
            let mut state = self.state.lock().expect("log lock");
            let replayed = state
                .recent
                .iter()
                .all(|message| writer.write_all(format!("{message}\n").as_bytes()).is_ok());
            if replayed {
                state.sessions.insert(id, writer);
            }
        }

        fn remove(&self, id: usize) {
            self.state.lock().expect("log lock").sessions.remove(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_published_values() {
        // The FNV-1a test vectors hash the bytes alone; each part here ends with a zero.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in b"a" {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        assert_eq!(hash, 0xaf63_dc4c_8601_ec8c);
        assert_ne!(fnv1a(&[b"a", b"b"]), fnv1a(&[b"ab", b""]));
    }

    #[test]
    fn a_socket_name_is_as_short_as_the_language_servers() {
        let name = socket_name(
            Path::new("/home/someone/a/very/deep/folder/of/gardens/garden"),
            Path::new("/usr/local/bin/lsg"),
        );
        let version = env!("CARGO_PKG_VERSION");
        assert!(name.starts_with(&format!("lsg-{version}-")));
        assert!(name.ends_with(".preview"));
        assert_eq!(
            name.len(),
            "lsg-".len() + version.len() + 1 + 16 + ".preview".len()
        );
    }
}
