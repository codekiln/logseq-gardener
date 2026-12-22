//! `lsg preview` serves a garden's pages as `lsg publish` writes them, and follows changes on
//! disk.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
    server: Option<Child>,
    address: String,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-preview-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let fixture = Self {
            root,
            server: None,
            address: String::new(),
        };
        fixture.write(
            "logseq/config.edn",
            "{:file/name-format :triple-lowbar\n :publishing/all-pages-public? true}\n",
        );
        fixture.write(
            "pages/Fruit___Apple.md",
            "- An apple is a [[Fruit]], see [[Pear]].\n\t- Crisp\n- ![photo](../assets/apple.png)\n",
        );
        fixture.write("pages/Pear.md", "- A pear, like [[Fruit/Apple]].\n");
        fixture.write("pages/Secret.md", "public:: false\n\n- Not for the site.\n");
        fixture.write("journals/2026_12_20.md", "- Ate [[Pear]]\n");
        fixture.write("assets/apple.png", "\u{89}PNG fake");
        fixture
    }

    fn garden(&self) -> PathBuf {
        self.root.join("garden")
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.garden().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn start(&mut self) {
        let mut server = Command::new(env!("CARGO_BIN_EXE_lsg"))
            .args(["preview", "--graph"])
            .arg(self.garden())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut line = String::new();
        BufReader::new(server.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        self.address = line
            .trim()
            .strip_prefix("http://")
            .unwrap()
            .trim_end_matches('/')
            .to_owned();
        self.server = Some(server);
    }

    /// The status, the headers and the body of a GET for `target`.
    fn get(&self, target: &str) -> (u16, String, Vec<u8>) {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        write!(
            stream,
            "GET {target} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.address
        )
        .unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        let split = response
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .unwrap();
        let head = String::from_utf8(response[..split].to_vec()).unwrap();
        let status = head[9..12].parse().unwrap();
        (status, head, response[split + 4..].to_vec())
    }

    /// Follow the address an editor opens for `file` to its page.
    fn open(&self, file: &Path) -> (String, String) {
        let (status, head, _) = self.get(&format!("/_lsg/open?file={}", file.display()));
        assert_eq!(status, 302, "{head}");
        let location = head
            .lines()
            .find_map(|line| line.strip_prefix("Location: "))
            .unwrap()
            .to_owned();
        let (status, _, body) = self.get(&location);
        assert_eq!(status, 200);
        (location, String::from_utf8(body).unwrap())
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(server) = &mut self.server {
            let _ = server.kill();
            let _ = server.wait();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The page without the script that reloads it after a change.
fn without_reload(html: &str) -> String {
    let start = html.find("<script data-lsg-preview>").unwrap();
    let end = start + html[start..].find("</script>").unwrap() + "</script>".len();
    format!("{}{}", &html[..start], &html[end..])
}

#[test]
fn serves_a_page_as_publish_writes_it_with_the_files_it_names() {
    let mut fixture = Fixture::new();
    let output = fixture.root.join("site");
    let published = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["publish", "--graph"])
        .arg(fixture.garden())
        .arg("--output")
        .arg(&output)
        .args([
            "--filename-format",
            "triple-lowbar",
            "--include-all",
            "--journals",
            "--readable-urls",
        ])
        .output()
        .unwrap();
    assert!(published.status.success(), "{published:?}");
    fixture.start();

    let (location, page) = fixture.open(&fixture.garden().join("pages/Fruit___Apple.md"));
    assert_eq!(location, "/Fruit/Apple/");
    assert_eq!(
        without_reload(&page),
        fs::read_to_string(output.join("Fruit/Apple/index.html")).unwrap()
    );

    // Every script, stylesheet, fragment and asset the page loads is served.
    for quote in ["src=\"", "href=\""] {
        for piece in page.split(quote).skip(1) {
            let target = &piece[..piece.find('"').unwrap()];
            let target = target.split('#').next().unwrap();
            // Links to other pages, the page list and the graph view come with issue #1330.
            let navigation = target.ends_with(".html") && !target.starts_with("_refs/");
            if target.is_empty()
                || target.starts_with("http")
                || target.ends_with('/')
                || navigation
            {
                continue;
            }
            let (status, _, body) = fixture.get(&format!("/{target}"));
            assert_eq!(status, 200, "{target}");
            if let Ok(published) = fs::read(output.join(target)) {
                assert_eq!(body, published, "{target}");
            }
        }
    }
    // A relative path from the garden root works as an absolute one does.
    let (status, head, _) = fixture.get("/_lsg/open?file=pages/Pear.md");
    assert_eq!(status, 302);
    assert!(head.contains("Location: /Pear/"), "{head}");
}

#[test]
fn shows_a_page_publishing_withholds_and_explains_a_file_it_cannot_show() {
    let mut fixture = Fixture::new();
    fixture.start();
    let (location, page) = fixture.open(&fixture.garden().join("pages/Secret.md"));
    assert_eq!(location, "/Secret/");
    assert!(page.contains("Not for the site."));

    let (status, _, body) = fixture.get("/_lsg/open?file=README.md");
    assert_eq!(status, 404);
    assert!(String::from_utf8(body).unwrap().contains("README.md"));
    let (status, _, _) = fixture.get("/No/Such/Page/");
    assert_eq!(status, 404);
}

#[test]
fn a_change_on_disk_shows_after_the_garden_is_prepared_again() {
    let mut fixture = Fixture::new();
    fixture.start();
    let pear = fixture.garden().join("pages/Pear.md");
    let (_, page) = fixture.open(&pear);
    assert!(page.contains("A pear"));
    let (_, _, before) = fixture.get("/_lsg/revision");

    fixture.write("pages/Pear.md", "- A ripe pear.\n");
    // On macOS the watcher compares modification times in whole seconds, so a write in the
    // same second as the server's first look at the file goes unseen until the next write.
    // Date this write as a later save would be dated; issue #1445 tracks the same-second save.
    fs::File::options()
        .write(true)
        .open(&pear)
        .unwrap()
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(2))
        .unwrap();
    let started = Instant::now();
    loop {
        let (_, _, now) = fixture.get("/_lsg/revision");
        if now != before {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the revision stayed {}",
            String::from_utf8_lossy(&before)
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let (_, page) = fixture.open(&pear);
    assert!(page.contains("A ripe pear."), "{page}");
}

#[test]
fn leaves_out_a_title_two_files_share_and_serves_the_rest() {
    let mut fixture = Fixture::new();
    fixture.write("notes/a/README.md", "- One readme\n");
    fixture.write("notes/b/README.md", "- Another readme\n");
    let mut server = Command::new(env!("CARGO_BIN_EXE_lsg"))
        .args(["preview", "--graph"])
        .arg(fixture.garden())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(server.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let mut errors = BufReader::new(server.stderr.take().unwrap());
    fixture.address = line
        .trim()
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned();
    fixture.server = Some(server);
    let (location, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert_eq!(location, "/Pear/");
    assert!(page.contains("A pear"));
    let mut said = String::new();
    errors.read_line(&mut said).unwrap();
    assert!(said.contains("left out README"), "{said}");
}
