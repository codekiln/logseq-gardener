//! One server for every editor of a garden.
//!
//! `lsg lsp` reads the editor's `initialize` request, finds the garden root and connects to
//! the garden's server through a Unix socket, starting the server when none answers. Then
//! it relays: each message from the editor goes to the server and each message from the
//! server goes to the editor, unchanged. The editor still talks to `lsg lsp` over standard
//! input and output.
//!
//! The socket is `lsg-<version>-<key>.sock` in `$XDG_RUNTIME_DIR/lsg/`, or in
//! `lsg-<uid>/` in the system's temporary folder, a folder only its user can open. `<key>`
//! is the FNV-1a hash of the garden root's real path and the real path of the running
//! `lsg`, so each garden and each build of `lsg` has its own server. Before relaying, the
//! relay sends the server one line naming the root and the executable, and the server
//! answers `ok`, or `other` when it serves another garden after a hash collision.

use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use crossbeam_channel::{Receiver, Sender};
use lsp_server::{Connection, Message, Notification};
use lsp_types::notification::{LogMessage, Notification as _};
use lsp_types::request::{Initialize, Request as _};
use lsp_types::{InitializeParams, LogMessageParams, MessageType};

use crate::server::{Exit, client_folder, garden_root};

/// How long the shared server waits after its last editor leaves before it exits, unless
/// `LSG_LSP_IDLE_EXIT_SECONDS` names another number of seconds.
const IDLE_EXIT: Duration = Duration::from_secs(60);

/// How long a relay waits for a server it started to listen.
const START_WAIT: Duration = Duration::from_secs(10);

/// The variable that sets [`IDLE_EXIT`] in seconds, so a test waits a second, not a minute.
pub const IDLE_EXIT_VARIABLE: &str = "LSG_LSP_IDLE_EXIT_SECONDS";

/// Serve the editor on standard input and output in this process, as `lsg lsp --alone`
/// does.
pub fn run_alone() -> Exit {
    let (connection, writer) = stdio(None);
    finish(crate::serve(connection), writer)
}

/// Serve the editor on standard input and output through the garden's shared server,
/// starting it when none runs, or alone when the editor's folder is in no garden or the
/// server cannot start.
pub fn run() -> Exit {
    #[cfg(unix)]
    {
        unix::relay()
    }
    #[cfg(not(unix))]
    {
        run_alone()
    }
}

/// Run the shared server of the garden at `root`, as the relay starts it.
pub fn run_server(root: &Path) -> Exit {
    #[cfg(unix)]
    {
        unix::server(root)
    }
    #[cfg(not(unix))]
    {
        let _ = root;
        Exit::Failed("lsg lsp shares a server only on Linux and macOS".to_owned())
    }
}

/// After [`crate::serve`] returns: wait until every message reached the editor.
fn finish(exit: Exit, writer: JoinHandle<io::Result<()>>) -> Exit {
    match exit {
        // `serve` dropped the connection, so the writer ends once it has written every
        // message.
        Exit::Clean => match writer.join() {
            Ok(Ok(())) => Exit::Clean,
            Ok(Err(error)) => Exit::Failed(format!("cannot write to the client: {error}")),
            Err(_) => Exit::Failed("cannot write to the client".to_owned()),
        },
        // The client is gone or was told why; the reader may still wait on standard input.
        failed => failed,
    }
}

/// A connection over standard input and output, whose first message is `first` when the
/// relay already read it.
fn stdio(first: Option<Message>) -> (Connection, JoinHandle<io::Result<()>>) {
    let (to_main, receiver) = crossbeam_channel::bounded::<Message>(0);
    std::thread::spawn(move || {
        if let Some(first) = first
            && to_main.send(first).is_err()
        {
            return;
        }
        let mut input = io::stdin().lock();
        while let Ok(Some(message)) = Message::read(&mut input) {
            let exit = matches!(&message, Message::Notification(n) if n.method == "exit");
            if to_main.send(message).is_err() || exit {
                break;
            }
        }
    });
    let (sender, from_main) = crossbeam_channel::bounded::<Message>(0);
    let writer = std::thread::spawn(move || {
        let mut output = io::stdout().lock();
        for message in from_main {
            message.write(&mut output)?;
        }
        Ok(())
    });
    (Connection { sender, receiver }, writer)
}

/// The garden root, with symbolic links resolved, that an `initialize` request names.
fn requested_root(message: &Message) -> Option<PathBuf> {
    let Message::Request(request) = message else {
        return None;
    };
    if request.method != Initialize::METHOD {
        return None;
    }
    let params: InitializeParams = serde_json::from_value(request.params.clone()).ok()?;
    garden_root(&client_folder(&params)?)?.canonicalize().ok()
}

/// A line for the editor's log, sent before the server answers `initialize`.
fn log_line(message: &str) -> Message {
    Notification::new(
        LogMessage::METHOD.to_owned(),
        LogMessageParams {
            typ: MessageType::INFO,
            message: message.to_owned(),
        },
    )
    .into()
}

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

/// The socket's file name for a garden root and an executable, both with symbolic links
/// resolved.
fn socket_name(root: &Path, executable: &Path) -> String {
    let key = fnv1a(&[
        root.as_os_str().as_encoded_bytes(),
        executable.as_os_str().as_encoded_bytes(),
    ]);
    format!("lsg-{}-{key:016x}.sock", crate::VERSION)
}

/// How long the server waits after its last session ends.
fn idle_exit() -> Duration {
    std::env::var(IDLE_EXIT_VARIABLE)
        .ok()
        .and_then(|seconds| seconds.trim().parse::<f64>().ok())
        .filter(|seconds| *seconds >= 0.0)
        .map_or(IDLE_EXIT, Duration::from_secs_f64)
}

/// Read one line, a byte at a time, so nothing after it is taken from the stream.
fn read_line(stream: &mut impl io::Read) -> io::Result<String> {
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

/// Copy messages from `from` to `to` until `from` ends or sends `exit`. Sets `clean` when
/// `from` sent `shutdown` and then `exit`.
fn pump(from: &mut impl BufRead, to: &mut impl Write, clean: &AtomicBool) {
    let mut shut_down = false;
    while let Ok(Some(message)) = Message::read(from) {
        let exited = match &message {
            Message::Request(request) if request.method == "shutdown" => {
                shut_down = true;
                false
            }
            Message::Notification(notification) => notification.method == "exit",
            _ => false,
        };
        // Recorded before `exit` goes on, because the other side may close the connection as
        // soon as `exit` arrives, before this function returns.
        if exited && shut_down {
            clean.store(true, Ordering::SeqCst);
        }
        if message.write(to).is_err() || exited {
            break;
        }
    }
}

/// A connection to one relay, over a socket the shared server accepted.
fn socket_connection<S>(stream: S) -> io::Result<Connection>
where
    S: io::Read + Write + Send + 'static + TryCloneStream,
{
    let reading = stream.try_clone_stream()?;
    let (to_main, receiver): (Sender<Message>, Receiver<Message>) = crossbeam_channel::unbounded();
    std::thread::Builder::new()
        .name("lsg-session-read".to_owned())
        .spawn(move || {
            let mut input = BufReader::new(reading);
            while let Ok(Some(message)) = Message::read(&mut input) {
                if to_main.send(message).is_err() {
                    break;
                }
            }
        })?;
    let (sender, from_main): (Sender<Message>, Receiver<Message>) = crossbeam_channel::unbounded();
    std::thread::Builder::new()
        .name("lsg-session-write".to_owned())
        .spawn(move || {
            let mut output = stream;
            for message in from_main {
                if message.write(&mut output).is_err() {
                    break;
                }
            }
            output.close_stream();
        })?;
    Ok(Connection { sender, receiver })
}

/// A stream that a reader thread and a writer thread can share.
trait TryCloneStream: Sized {
    fn try_clone_stream(&self) -> io::Result<Self>;
    /// Close both directions, so the other end reads the end of the stream.
    fn close_stream(&self);
}

#[cfg(unix)]
impl TryCloneStream for std::os::unix::net::UnixStream {
    fn try_clone_stream(&self) -> io::Result<Self> {
        self.try_clone()
    }

    fn close_stream(&self) {
        let _ = self.shutdown(std::net::Shutdown::Both);
    }
}

#[cfg(unix)]
mod unix {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufReader, Write};
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use lsp_server::Message;
    use serde_json::json;

    use super::{
        START_WAIT, finish, idle_exit, log_line, pump, read_line, requested_root,
        socket_connection, socket_name, stdio,
    };
    use crate::server::{Exit, Sharing, serve_shared};

    /// The folder that holds the sockets, created with mode `0700` when missing. Refuses
    /// a folder another user owns or others can open.
    /// The room for a socket's path in `sockaddr_un`, ending zero included.
    const SOCKET_PATH_LIMIT: usize = {
        // SAFETY: sockaddr_un is plain data, for which all zeros is a valid value.
        let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        address.sun_path.len()
    };

    fn socket_folder() -> io::Result<PathBuf> {
        let folder = match std::env::var_os("XDG_RUNTIME_DIR").filter(|value| !value.is_empty()) {
            Some(runtime) => PathBuf::from(runtime).join("lsg"),
            None => {
                // SAFETY: getuid has no preconditions and cannot fail.
                let uid = unsafe { libc::getuid() };
                std::env::temp_dir().join(format!("lsg-{uid}"))
            }
        };
        match fs::DirBuilder::new().mode(0o700).create(&folder) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        let metadata = fs::symlink_metadata(&folder)?;
        // SAFETY: getuid has no preconditions and cannot fail.
        let uid = unsafe { libc::getuid() };
        if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o077 != 0 {
            return Err(io::Error::other(format!(
                "{} must be a folder that only its user can open",
                folder.display()
            )));
        }
        Ok(folder)
    }

    /// The socket of the garden at `root` for this executable.
    fn socket_path(root: &Path) -> io::Result<PathBuf> {
        let executable = std::env::current_exe()?.canonicalize()?;
        let socket = socket_folder()?.join(socket_name(root, &executable));
        // A socket's path must fit in `sockaddr_un`, which holds 104 bytes on macOS and 108
        // on Linux, ending zero included; a longer one could never be bound.
        if socket.as_os_str().len() >= SOCKET_PATH_LIMIT {
            return Err(io::Error::other(format!(
                "the socket path {} is too long; set XDG_RUNTIME_DIR to a shorter folder",
                socket.display()
            )));
        }
        Ok(socket)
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
                .open(socket.with_extension("lock"))?;
            // SAFETY: the descriptor is open for as long as `file` lives.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { _file: file })
        }
    }

    /// Connect to the server at `socket` and agree that it serves `root`. Answers `None`
    /// when it serves another garden.
    fn connect(socket: &Path, root: &Path) -> io::Result<Option<UnixStream>> {
        let mut stream = UnixStream::connect(socket)?;
        let executable = std::env::current_exe()?.canonicalize()?;
        let line = json!({ "root": root, "executable": executable }).to_string();
        stream.write_all(format!("{line}\n").as_bytes())?;
        let answer = read_line(&mut stream)?;
        // A server whose garden folder was deleted and made again serves a folder that is
        // gone, so the relay starts a server for the new one.
        if answer == "gone" {
            return Err(io::Error::other("the server's garden folder was replaced"));
        }
        Ok((answer == "ok").then_some(stream))
    }

    /// Connect to the garden's server, starting it under the lock when none answers.
    fn connect_or_start(socket: &Path, root: &Path) -> Result<Option<UnixStream>, String> {
        if let Ok(found) = connect(socket, root) {
            return Ok(found);
        }
        let lock = Lock::take(socket)
            .map_err(|error| format!("cannot lock {}: {error}", socket.display()))?;
        // Another relay may have started the server while this one waited for the lock.
        if let Ok(found) = connect(socket, root) {
            return Ok(found);
        }
        // A socket file that no server answers was left by a server that ended without
        // removing it.
        if socket.exists() {
            fs::remove_file(socket)
                .map_err(|error| format!("cannot remove {}: {error}", socket.display()))?;
        }
        let executable = std::env::current_exe()
            .map_err(|error| format!("cannot find the running lsg: {error}"))?;
        let mut command = Command::new(executable);
        command
            .args(["lsp", "--serve-garden"])
            .arg(root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        // SAFETY: setsid is safe to call between fork and exec; it only makes the child
        // lead a new session, so it outlives this relay and its editor.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        let mut child = command
            .spawn()
            .map_err(|error| format!("cannot start the shared server: {error}"))?;
        let started = Instant::now();
        let found = loop {
            match connect(socket, root) {
                Ok(found) => break found,
                Err(_) if matches!(child.try_wait(), Ok(Some(_))) => {
                    return Err("the shared server ended before it listened".to_owned());
                }
                Err(_) if started.elapsed() < START_WAIT => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => {
                    std::thread::spawn(move || child.wait());
                    return Err(format!(
                        "the shared server did not listen at {} within {} seconds: {error}",
                        socket.display(),
                        START_WAIT.as_secs()
                    ));
                }
            }
        };
        drop(lock);
        // Reap the server if it ends before this relay does.
        std::thread::spawn(move || child.wait());
        Ok(found)
    }

    /// Serve the editor through the shared server, or alone when that is not possible.
    pub(super) fn relay() -> Exit {
        let mut input = io::stdin().lock();
        let first = match Message::read(&mut input) {
            Ok(Some(first)) => first,
            Ok(None) => return Exit::Failed("the client sent nothing".to_owned()),
            Err(error) => return Exit::Failed(format!("cannot read the client: {error}")),
        };
        drop(input);
        // A folder outside every garden gets the error that a server serving alone gives.
        let Some(root) = requested_root(&first) else {
            return alone(first, None);
        };
        let socket = match socket_path(&root) {
            Ok(socket) => socket,
            Err(error) => {
                return alone(
                    first,
                    Some(format!("lsg lsp serves this editor alone: {error}")),
                );
            }
        };
        let stream = match connect_or_start(&socket, &root) {
            Ok(Some(stream)) => stream,
            Ok(None) => {
                return alone(
                    first,
                    Some(format!(
                        "lsg lsp serves this editor alone: the server at {} serves another garden",
                        socket.display()
                    )),
                );
            }
            Err(reason) => {
                return alone(
                    first,
                    Some(format!("lsg lsp serves this editor alone: {reason}")),
                );
            }
        };
        forward(first, stream)
    }

    /// Serve alone in this process, after logging `reason` to the editor.
    fn alone(first: Message, reason: Option<String>) -> Exit {
        if let Some(reason) = reason {
            let mut output = io::stdout().lock();
            let _ = log_line(&reason).write(&mut output);
        }
        let (connection, writer) = stdio(Some(first));
        finish(crate::serve(connection), writer)
    }

    /// Pass messages between the editor and the server until the session ends.
    fn forward(first: Message, stream: UnixStream) -> Exit {
        let Ok(mut up) = stream.try_clone() else {
            return Exit::Failed("cannot use the shared server's socket".to_owned());
        };
        let down = stream;
        if first.write(&mut up).is_err() {
            return Exit::Failed("the shared server closed the connection".to_owned());
        }
        let clean = Arc::new(AtomicBool::new(false));
        let editor_clean = Arc::clone(&clean);
        std::thread::spawn(move || {
            let mut input = io::stdin().lock();
            pump(&mut input, &mut up, &editor_clean);
            // The server reads the end of the session; it closes the socket after `exit`.
            let _ = up.shutdown(std::net::Shutdown::Write);
        });
        let mut from_server = BufReader::new(down);
        let mut output = io::stdout().lock();
        pump(&mut from_server, &mut output, &AtomicBool::new(false));
        let _ = output.flush();
        drop(output);
        // The server closed the socket: after the editor's `exit`, or because it ended.
        if clean.load(Ordering::SeqCst) {
            return Exit::Clean;
        }
        Exit::Failed("the shared lsg lsp server ended the session".to_owned())
    }

    /// Run the garden's shared server: listen on its socket, serve every relay that
    /// connects, and exit once no session has been connected for the idle time.
    pub(super) fn server(root: &Path) -> Exit {
        let root = match root.canonicalize() {
            Ok(root) => root,
            Err(error) => return Exit::Failed(format!("cannot read {}: {error}", root.display())),
        };
        let socket = match socket_path(&root) {
            Ok(socket) => socket,
            Err(error) => return Exit::Failed(error.to_string()),
        };
        let listener = match UnixListener::bind(&socket) {
            Ok(listener) => listener,
            Err(error) => {
                return Exit::Failed(format!("cannot listen at {}: {error}", socket.display()));
            }
        };
        let _ = fs::set_permissions(&socket, fs::Permissions::from_mode(0o600));
        let identity = |path: &Path| fs::symlink_metadata(path).ok().map(|m| (m.dev(), m.ino()));
        let ours = identity(&socket);
        let garden = identity(&root);
        let executable = std::env::current_exe()
            .and_then(|path| path.canonicalize())
            .ok();
        let (incoming, connections) = crossbeam_channel::unbounded();
        {
            let root = root.clone();
            std::thread::Builder::new()
                .name("lsg-listen".to_owned())
                .spawn(move || {
                    for stream in listener.incoming().flatten() {
                        let incoming = incoming.clone();
                        let root = root.clone();
                        let executable = executable.clone();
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
                            let answer = if same && identity(&root) != garden {
                                "gone\n"
                            } else if same {
                                "ok\n"
                            } else {
                                "other\n"
                            };
                            if stream.write_all(answer.as_bytes()).is_err() || answer != "ok\n" {
                                return;
                            }
                            if let Ok(connection) = socket_connection(stream) {
                                let _ = incoming.send(connection);
                            }
                        });
                    }
                })
                .ok();
        }
        let watched = socket.clone();
        let watched_root = root.clone();
        let exit = serve_shared(
            root,
            Sharing {
                incoming: connections,
                idle: idle_exit(),
                still_listening: Box::new(move || {
                    identity(&watched) == ours && identity(&watched_root) == garden
                }),
            },
        );
        if identity(&socket) == ours {
            let _ = fs::remove_file(&socket);
        }
        exit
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
    fn a_socket_name_fits_the_shortest_limit() {
        let name = socket_name(
            Path::new("/home/someone/a/very/deep/folder/of/gardens/garden"),
            Path::new("/usr/local/bin/lsg"),
        );
        assert!(name.starts_with(&format!("lsg-{}-", crate::VERSION)));
        assert!(name.ends_with(".sock"));
        assert_eq!(
            name.len(),
            "lsg-".len() + crate::VERSION.len() + 1 + 16 + ".sock".len()
        );
    }
}
