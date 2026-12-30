//! Where a garden's shared servers listen: the socket folder, the key and the lock that
//! `lsg lsp` and `lsg preview` both use.
//!
//! The folder is `$XDG_RUNTIME_DIR/lsg/`, or `lsg-<uid>/` in the system's temporary folder,
//! a folder only its user can open. Each socket is `lsg-<version>-<key>.<ending>`, where
//! `<key>` is the FNV-1a hash of the garden root's real path and the real path of the
//! running `lsg`, so each garden and each build of `lsg` has its own servers. A garden's
//! language server and preview server share the key and differ in the ending, so a person
//! listing the folder sees each garden's servers under one name. Each server has its own
//! lock, so starting one never waits on the other.
//!
//! An editor that is already attached finds its server by this path, so a change to the
//! folder, the key or an ending moves every garden's servers.

// Windows always serves alone, so only the tests use the shared parts there.
#![cfg_attr(not(unix), allow(dead_code))]

use std::path::{Path, PathBuf};

/// A garden's shared server, which sets the ending of its socket and lock files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Server {
    /// The shared `lsg lsp`: `lsg-<version>-<key>.sock`, locked by `.lock`.
    Language,
    /// The shared `lsg preview`: `lsg-<version>-<key>.preview`, locked by `.preview.lock`.
    Preview,
}

impl Server {
    /// The ending of the server's socket file.
    fn socket_ending(self) -> &'static str {
        match self {
            Self::Language => "sock",
            Self::Preview => "preview",
        }
    }

    /// The server's lock file, beside its socket `socket`.
    fn lock_path(self, socket: &Path) -> PathBuf {
        socket.with_extension(match self {
            Self::Language => "lock",
            Self::Preview => "preview.lock",
        })
    }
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

/// The socket's file name for `server`, a garden root and an executable, both with symbolic
/// links resolved.
fn socket_name(server: Server, root: &Path, executable: &Path) -> String {
    let key = fnv1a(&[
        root.as_os_str().as_encoded_bytes(),
        executable.as_os_str().as_encoded_bytes(),
    ]);
    format!(
        "lsg-{}-{key:016x}.{}",
        crate::VERSION,
        server.socket_ending()
    )
}

#[cfg(unix)]
pub use unix::{Lock, executable, socket_path};

#[cfg(unix)]
mod unix {
    use std::fs::{self, File, OpenOptions};
    use std::io;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};

    use super::{Server, socket_name};

    /// The room for a socket's path in `sockaddr_un`, ending zero included.
    const SOCKET_PATH_LIMIT: usize = {
        // SAFETY: sockaddr_un is plain data, for which all zeros is a valid value.
        let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        address.sun_path.len()
    };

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
    pub fn executable() -> io::Result<PathBuf> {
        std::env::current_exe()?.canonicalize()
    }

    /// The socket of `server` for the garden at `root` and this executable.
    pub fn socket_path(server: Server, root: &Path) -> io::Result<PathBuf> {
        let socket = socket_folder()?.join(socket_name(server, root, &executable()?));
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

    /// An exclusive lock on the file beside a server's socket, held until it drops and
    /// closes the file.
    pub struct Lock {
        _file: File,
    }

    impl Lock {
        /// Wait for the lock of `server`, whose socket is `socket`.
        pub fn take(server: Server, socket: &Path) -> io::Result<Self> {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .mode(0o600)
                .open(server.lock_path(socket))?;
            // SAFETY: the descriptor is open for as long as `file` lives.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } != 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(Self { _file: file })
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

    /// Editors already attached find their servers by these names, so they must not change.
    #[test]
    fn a_gardens_servers_keep_their_socket_names() {
        let root = Path::new("/home/someone/gardens/garden");
        let executable = Path::new("/usr/local/bin/lsg");
        let version = crate::VERSION;
        assert_eq!(
            socket_name(Server::Language, root, executable),
            format!("lsg-{version}-fabf4c68e94356cf.sock")
        );
        assert_eq!(
            socket_name(Server::Preview, root, executable),
            format!("lsg-{version}-fabf4c68e94356cf.preview")
        );
    }

    #[test]
    fn a_socket_name_fits_the_shortest_limit() {
        let root = Path::new("/home/someone/a/very/deep/folder/of/gardens/garden");
        let executable = Path::new("/usr/local/bin/lsg");
        for (server, ending) in [(Server::Language, ".sock"), (Server::Preview, ".preview")] {
            let name = socket_name(server, root, executable);
            assert!(name.starts_with(&format!("lsg-{}-", crate::VERSION)));
            assert!(name.ends_with(ending));
            assert_eq!(
                name.len(),
                "lsg-".len() + crate::VERSION.len() + 1 + 16 + ending.len()
            );
        }
    }

    #[test]
    fn each_server_locks_its_own_file() {
        assert_eq!(
            Server::Language.lock_path(Path::new("/run/lsg/lsg-1.2.3-00000000000000ab.sock")),
            Path::new("/run/lsg/lsg-1.2.3-00000000000000ab.lock")
        );
        assert_eq!(
            Server::Preview.lock_path(Path::new("/run/lsg/lsg-1.2.3-00000000000000ab.preview")),
            Path::new("/run/lsg/lsg-1.2.3-00000000000000ab.preview.lock")
        );
    }
}
