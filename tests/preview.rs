//! `lsg preview` serves a garden's pages as `lsg publish` writes them, and follows changes on
//! disk.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Fixture {
    root: PathBuf,
    /// The folder that holds the shared servers' sockets, kept short because macOS limits a
    /// socket's path to 104 bytes.
    runtime: PathBuf,
    server: Option<Child>,
    address: String,
    /// The server's standard input, for the paths an editor sends.
    stdin: Option<ChildStdin>,
    /// The lines the server has printed on stderr.
    stderr: Arc<Mutex<Vec<String>>>,
}

impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "lsg-preview-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let runtime = std::env::temp_dir().join(format!(
            "l{:x}{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&runtime).unwrap();
        let fixture = Self {
            root,
            runtime,
            server: None,
            address: String::new(),
            stdin: None,
            stderr: Arc::default(),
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

    /// The cache folder the preview is given, inside the fixture, never the user's own.
    fn cache(&self) -> PathBuf {
        self.root.join("cache")
    }

    /// Stop the editor's `lsg preview`, and wait until the shared server it used exits.
    fn stop(&mut self) {
        if let Some(mut server) = self.server.take() {
            let _ = server.kill();
            let _ = server.wait();
        }
        let started = Instant::now();
        while !self.sockets().is_empty() {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the shared server is still running: {:?}",
                self.sockets()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The preview sockets in the runtime folder.
    fn sockets(&self) -> Vec<PathBuf> {
        sockets(&self.runtime)
    }

    /// A command for `lsg preview` with this fixture's cache and runtime folders, whose shared
    /// servers exit a fraction of a second after their last editor leaves.
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_lsg"));
        command
            .arg("preview")
            .env("XDG_CACHE_HOME", self.cache())
            .env("XDG_RUNTIME_DIR", &self.runtime)
            .env("LSG_PREVIEW_IDLE_EXIT_SECONDS", "0.3");
        command
    }

    /// Save `text` to `name`, and wait until the garden is prepared again. The save may fall
    /// in the same second as the server's first look at the file, which the watcher notices
    /// on macOS too.
    fn edit(&self, name: &str, text: &str) {
        let (_, _, before) = self.get("/_lsg/revision");
        self.write(name, text);
        let started = Instant::now();
        loop {
            let (_, _, now) = self.get("/_lsg/revision");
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
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.garden().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn start(&mut self) {
        let mut server = self
            .command()
            .arg("--graph")
            .arg(self.garden())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        self.stdin = server.stdin.take();
        let stderr = server.stderr.take().unwrap();
        let lines = Arc::clone(&self.stderr);
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                lines.lock().unwrap().push(line);
            }
        });
        let line = first_line(&mut server);
        self.address = line
            .trim()
            .strip_prefix("http://")
            .unwrap()
            .trim_end_matches('/')
            .to_owned();
        self.server = Some(server);
    }

    /// Wait until the server prints a line on stderr that contains `text`, and return its
    /// position among the lines.
    fn wait_for_line(&self, text: &str) -> usize {
        let started = Instant::now();
        loop {
            if let Some(index) = self
                .stderr
                .lock()
                .unwrap()
                .iter()
                .position(|line| line.contains(text))
            {
                return index;
            }
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "stderr never said {text:?}: {:?}",
                self.stderr.lock().unwrap()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// The tag in the reload script of the page at `route`.
    fn tag(&self, route: &str) -> String {
        let (status, _, body) = self.get(route);
        assert_eq!(status, 200, "{route}");
        let page = String::from_utf8(body).unwrap();
        let start = page.find("seen='").unwrap() + "seen='".len();
        page[start..start + page[start..].find('\'').unwrap()].to_owned()
    }

    /// The status, the headers and the body of a GET for `target`.
    fn get(&self, target: &str) -> (u16, String, Vec<u8>) {
        let mut stream = connect(&self.address);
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
        self.stop();
        let _ = fs::remove_dir_all(&self.root);
        let _ = fs::remove_dir_all(&self.runtime);
    }
}

/// The preview sockets in a runtime folder.
fn sockets(runtime: &Path) -> Vec<PathBuf> {
    fs::read_dir(runtime.join("lsg"))
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == "preview")
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The page without the script that reloads it after a change.
fn without_reload(html: &str) -> String {
    let start = html.find("<script data-lsg-preview>").unwrap();
    let end = start + html[start..].find("</script>").unwrap() + "</script>".len();
    format!("{}{}", &html[..start], &html[end..])
}

/// The addresses inside the site that `html` loads or links to, without their fragments.
fn targets(html: &str) -> Vec<String> {
    let mut targets = Vec::new();
    for quote in ["src=\"", "href=\""] {
        for piece in html.split(quote).skip(1) {
            let target = &piece[..piece.find('"').unwrap()];
            let target = target.split('#').next().unwrap();
            // `<base href="../../">` names the site root from inside a page's folder.
            if !target.is_empty()
                && !target.contains(':')
                && !target.starts_with("//")
                && !target.starts_with("..")
            {
                targets.push(target.to_owned());
            }
        }
    }
    targets
}

/// Publish the fixture's garden as the preview prepares it, and return the site's folder.
fn publish(fixture: &Fixture) -> PathBuf {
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
            "--search",
        ])
        .output()
        .unwrap();
    assert!(published.status.success(), "{published:?}");
    output
}

#[test]
fn serves_a_page_as_publish_writes_it_with_the_files_it_names() {
    let mut fixture = Fixture::new();
    // The preview shows and searches a page publishing withholds, so the search files would
    // differ by it.
    fs::remove_file(fixture.garden().join("pages/Secret.md")).unwrap();
    let output = publish(&fixture);
    fixture.start();

    let (location, page) = fixture.open(&fixture.garden().join("pages/Fruit___Apple.md"));
    assert_eq!(location, "/Fruit/Apple/");
    assert_eq!(
        without_reload(&page),
        fs::read_to_string(output.join("Fruit/Apple/index.html")).unwrap()
    );

    // Every script, stylesheet, fragment and asset the page loads is served.
    for target in targets(&page) {
        let (status, _, body) = fixture.get(&format!("/{target}"));
        assert_eq!(status, 200, "{target}");
        if !target.ends_with('/')
            && !target.ends_with(".html")
            && let Ok(published) = fs::read(output.join(&target))
        {
            assert_eq!(body, published, "{target}");
        }
    }
    // A relative path from the garden root works as an absolute one does.
    let (status, head, _) = fixture.get("/_lsg/open?file=pages/Pear.md");
    assert_eq!(status, 302);
    assert!(head.contains("Location: /Pear/"), "{head}");
}

#[test]
fn serves_the_search_files_as_publish_writes_them() {
    let mut fixture = Fixture::new();
    fs::remove_file(fixture.garden().join("pages/Secret.md")).unwrap();
    let output = publish(&fixture);
    fixture.start();

    let (_, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert!(page.contains("rel=\"lsg-search\""), "{page}");
    // The search files are built when a page first asks for one, and match the published
    // files: the manifest, the engine, the title index, the shards and the block chunks.
    let mut served = 0;
    for entry in fs::read_dir(&output).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.starts_with("lsg-search") {
            let (status, _, body) = fixture.get(&format!("/{name}"));
            assert_eq!(status, 200, "{name}");
            assert_eq!(body, fs::read(&path).unwrap(), "{name}");
            served += 1;
        }
    }
    assert!(served > 4, "only {served} search files were published");
}

#[test]
fn searches_a_page_publishing_withholds() {
    let mut fixture = Fixture::new();
    fixture.start();

    let (status, _, manifest) = fixture.get("/lsg-search-manifest.json");
    assert_eq!(status, 200);
    let manifest = String::from_utf8(manifest).unwrap();
    let digest = manifest
        .split("\"titles\":\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap();
    let (status, _, titles) = fixture.get(&format!("/lsg-search-titles-{digest}.json"));
    assert_eq!(status, 200);
    assert!(String::from_utf8(titles).unwrap().contains("Secret"));
}

/// The published file for a route: a folder's `index.html`, or the file itself. A route
/// escapes what an address cannot hold as written, such as the space in a journal's title.
fn published_file(output: &Path, route: &str) -> Vec<u8> {
    let route = percent_decoded(route);
    let path = if route.is_empty() || route.ends_with('/') {
        output.join(&route).join("index.html")
    } else {
        output.join(&route)
    };
    fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn serves_every_page_a_link_leads_to_as_publish_writes_it() {
    let mut fixture = Fixture::new();
    // Pages with no file: a namespace parent (`Fruit`), names that only a link, a tag and a
    // property value give, and a journal nobody wrote.
    fixture.write(
        "pages/Pear.md",
        "season:: [[Autumn]]\n\n- A pear, like [[Fruit/Apple]], from the [[Orchard]]. #harvest\n- Picked on [[Dec 19th, 2026]].\n",
    );
    // The preview shows a page publishing withholds, so the lists would differ by it.
    fs::remove_file(fixture.garden().join("pages/Secret.md")).unwrap();
    let output = publish(&fixture);
    fixture.start();

    let pages = [
        "Fruit/",
        "Orchard/",
        "harvest/",
        "Autumn/",
        "Dec%2019th%2C%202026/",
        "Dec%2020th%2C%202026/",
    ];
    // Follow every link from the home page, the page list, the graph view and each page.
    let mut waiting: Vec<String> = ["", "pages.html", "graph.html", "_pages/list.json"]
        .into_iter()
        .chain(pages)
        .map(str::to_owned)
        .collect();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(route) = waiting.pop() {
        if !seen.insert(route.clone()) {
            continue;
        }
        let (status, _, body) = fixture.get(&format!("/{route}"));
        assert_eq!(status, 200, "{route}");
        let html = route.is_empty() || route.ends_with('/') || route.ends_with(".html");
        if !html {
            assert_eq!(body, published_file(&output, &route), "{route}");
            continue;
        }
        let page = String::from_utf8(body).unwrap();
        assert_eq!(
            without_reload(&page),
            String::from_utf8(published_file(&output, &route)).unwrap(),
            "{route}"
        );
        // A page's links are relative to the site root, which its `<base>` names.
        waiting.extend(targets(&page));
    }
    for route in pages {
        assert!(seen.contains(route), "a link leads to {route}: {seen:?}");
    }
    // The graph's layout and a page's graph data are computed when they are asked for.
    for entry in fs::read_dir(output.join("_graph"))
        .unwrap()
        .chain(fs::read_dir(output.join("_graph/p")).unwrap())
    {
        let path = entry.unwrap().path();
        if path.is_file() {
            let route = path
                .strip_prefix(&output)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let (status, _, body) = fixture.get(&format!("/{route}"));
            assert_eq!(status, 200, "{route}");
            assert_eq!(body, fs::read(&path).unwrap(), "{route}");
        }
    }
}

/// Decode the `%XX` escapes of an address.
fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let escaped = (bytes[index] == b'%' && index + 2 < bytes.len())
            .then(|| u8::from_str_radix(&text[index + 1..index + 3], 16).ok())
            .flatten();
        match escaped {
            Some(byte) => {
                out.push(byte);
                index += 3;
            }
            None => {
                out.push(bytes[index]);
                index += 1;
            }
        }
    }
    String::from_utf8(out).unwrap()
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
    fixture.edit("pages/Pear.md", "- A ripe pear.\n");
    let (_, page) = fixture.open(&pear);
    assert!(page.contains("A ripe pear."), "{page}");
}

#[test]
fn leaves_out_a_title_two_files_share_and_serves_the_rest() {
    let mut fixture = Fixture::new();
    fixture.write("pages/One.md", "title:: Shared\n- One page\n");
    fixture.write("pages/Two.md", "title:: Shared\n- Another page\n");
    fixture.start();
    let (location, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert_eq!(location, "/Pear/");
    assert!(page.contains("A pear"));
    fixture.wait_for_line("left out Shared");
}

#[test]
fn answers_a_page_while_the_graph_is_still_being_laid_out() {
    let mut fixture = Fixture::new();
    // Enough linked pages that laying out the graph takes seconds in a debug build.
    let pages = 1200;
    for page in 0..pages {
        fixture.write(
            &format!("pages/P{page}.md"),
            &format!(
                "- See [[P{}]], [[P{}]] and [[P{}]].\n",
                (page * 7 + 1) % pages,
                (page * 13 + 5) % pages,
                (page * 31 + 11) % pages
            ),
        );
    }
    fixture.start();
    // The first page waits for the garden to be prepared, which starts the layout.
    let (status, _, _) = fixture.get("/P1/");
    assert_eq!(status, 200);

    let graph_done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let graph = {
        let address = fixture.address.clone();
        let graph_done = std::sync::Arc::clone(&graph_done);
        std::thread::spawn(move || {
            let mut stream = connect(&address);
            write!(
                stream,
                "GET /_graph/default.bin HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut response = Vec::new();
            stream.read_to_end(&mut response).unwrap();
            graph_done.store(true, Ordering::SeqCst);
            response
        })
    };
    // fixed-wait: gives the graph request time to reach the server before asking for a page.
    // When it arrives later, the test checks less but cannot fail.
    std::thread::sleep(Duration::from_millis(100));
    let (status, _, body) = fixture.get("/P2/");
    assert_eq!(status, 200);
    assert!(String::from_utf8_lossy(&body).contains("P15"));
    assert!(
        !graph_done.load(Ordering::SeqCst),
        "the graph finished before the page answered, so the page may have waited for it"
    );
    let response = graph.join().unwrap();
    assert!(
        response.starts_with(b"HTTP/1.1 200"),
        "{:?}",
        &response[..12]
    );
}

#[test]
fn reads_the_kept_layout_after_an_edit_and_after_a_restart() {
    let mut fixture = Fixture::new();
    fixture.start();
    let graph = |fixture: &Fixture| {
        let (status, _, default) = fixture.get("/_graph/default.bin");
        assert_eq!(status, 200);
        let (status, _, journals) = fixture.get("/_graph/journals.bin");
        assert_eq!(status, 200);
        (default, journals)
    };
    let laid_out = graph(&fixture);
    let kept = fixture.cache().join("lsg").join("graph-layout");
    let layouts: Vec<PathBuf> = fs::read_dir(&kept)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(layouts.len(), 2, "{layouts:?}");
    // Move every kept node to the origin: an answer that follows comes from the cache.
    for layout in &layouts {
        let length = fs::metadata(layout).unwrap().len() as usize;
        fs::write(layout, vec![0; length]).unwrap();
    }

    // A change to a block's text, with no new link, keeps the nodes and links.
    fixture.edit("pages/Pear.md", "- A ripe pear, like [[Fruit/Apple]].\n");
    let after_edit = graph(&fixture);
    assert_ne!(after_edit, laid_out, "the graph was laid out again");

    fixture.stop();
    fixture.start();
    assert_eq!(
        graph(&fixture),
        after_edit,
        "a new run laid the graph out again"
    );

    // A new link changes the graph, so the preview lays it out and keeps it beside the old.
    fixture.edit(
        "pages/Pear.md",
        "- A ripe pear, like [[Fruit/Apple]] and [[Quince]].\n",
    );
    let with_link = graph(&fixture);
    assert_ne!(with_link.0, after_edit.0);
    assert_eq!(fs::read_dir(&kept).unwrap().count(), 4);
}

#[test]
fn renders_a_saved_page_from_its_text_before_preparing_the_garden_again() {
    let mut fixture = Fixture::new();
    fs::remove_file(fixture.garden().join("pages/Secret.md")).unwrap();
    fixture.start();
    fixture.wait_for_line("revision 1");
    fixture.write(
        "pages/Pear.md",
        "- A pear, like [[Fruit/Apple]].\n- A ripe pear.\n",
    );
    let rendered = fixture.wait_for_line("rendered pages/Pear.md from its new text");
    let (_, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert!(page.contains("A ripe pear."), "{page}");
    let fast = fixture.tag("/Pear/");

    // The preparation that follows serves the page publishing writes, with the same tag.
    let prepared = fixture.wait_for_line("revision 2");
    assert!(rendered < prepared);
    let output = publish(&fixture);
    let (_, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert_eq!(
        without_reload(&page),
        fs::read_to_string(output.join("Pear/index.html")).unwrap()
    );
    assert_eq!(fixture.tag("/Pear/"), fast);
}

#[test]
fn a_saved_custom_css_reloads_the_page_with_the_new_file() {
    let mut fixture = Fixture::new();
    fixture.write("logseq/custom.css", ".done { text-decoration: none }\n");
    fixture.start();
    let link = |page: &str| {
        page.split("href=\"")
            .find(|part| part.starts_with("custom.css?v="))
            .and_then(|part| part.split('"').next())
            .map(str::to_owned)
    };
    let (_, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    let before = link(&page).expect("the page links the garden's custom.css");
    let (_, _, css) = fixture.get(&format!("/{before}"));
    assert_eq!(css, b".done { text-decoration: none }\n");
    let tag = fixture.tag("/Pear/");

    fixture.edit("logseq/custom.css", ".done { opacity: 1 }\n");
    // The page's bytes change, so its reload script reloads it with the new link.
    assert_ne!(fixture.tag("/Pear/"), tag);
    let (_, page) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    let after = link(&page).expect("the page links the garden's custom.css");
    assert_ne!(after, before);
    let (_, _, css) = fixture.get(&format!("/{after}"));
    assert_eq!(css, b".done { opacity: 1 }\n");
}

#[test]
fn a_reload_request_answers_when_its_page_changes_and_not_for_another_page() {
    let mut fixture = Fixture::new();
    fixture.write("pages/Plum.md", "- A plum.\n");
    fixture.start();
    let before = fixture.tag("/Pear/");

    // A change to a page no link joins to Pear leaves Pear's tag alone.
    fixture.edit("pages/Plum.md", "- A sweet plum.\n");
    assert_eq!(fixture.tag("/Pear/"), before);

    let address = fixture.address.clone();
    let seen = before.clone();
    let waiting = std::thread::spawn(move || {
        let mut stream = connect(&address);
        write!(
            stream,
            "GET /_lsg/revision?route=Pear%2F&seen={seen} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response.rsplit("\r\n\r\n").next().unwrap().to_owned()
    });
    std::thread::sleep(Duration::from_millis(300));
    let saved = Instant::now();
    fixture.write("pages/Pear.md", "- A pear, changed.\n");
    let answer = waiting.join().unwrap();
    // The request answers when the page changes, not when its wait runs out.
    // clock-bound: the wait runs out after RELOAD_WAIT, well past this bound, and the answer
    // differs from `before` either way, so only the time tells the two apart.
    assert!(
        saved.elapsed() < Duration::from_secs(10),
        "{:?}",
        saved.elapsed()
    );
    assert_ne!(answer, before);
    assert_eq!(answer, fixture.tag("/Pear/"));
}

#[test]
fn a_path_on_standard_input_renders_the_page() {
    let mut fixture = Fixture::new();
    fixture.start();
    fixture.wait_for_line("revision 1");
    // An editor saves, then names the file on the server's standard input. The file keeps its
    // modification time, so on macOS only the path on standard input reports the save.
    let path = fixture.garden().join("pages/Pear.md");
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    fixture.write(
        "pages/Pear.md",
        "- A pear, like [[Fruit/Apple]].\n- Saved in an editor.\n",
    );
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    writeln!(fixture.stdin.as_mut().unwrap(), "{}", path.display()).unwrap();
    fixture.wait_for_line("rendered pages/Pear.md from its new text");
    let (_, page) = fixture.open(&path);
    assert!(page.contains("Saved in an editor."), "{page}");

    // Where the watcher reports the same save too, the page renders once.
    // fixed-wait: checks that no second render comes, which no event can signal.
    std::thread::sleep(Duration::from_millis(1500));
    let renders = fixture
        .stderr
        .lock()
        .unwrap()
        .iter()
        .filter(|line| line.contains("rendered pages/Pear.md"))
        .count();
    assert_eq!(renders, 1);

    // A file outside the folders the preview watches changes nothing.
    let outside = fixture.garden().join("scripts/run.sh");
    fixture.write("scripts/run.sh", "echo\n");
    writeln!(fixture.stdin.as_mut().unwrap(), "{}", outside.display()).unwrap();
    // fixed-wait: checks that nothing renders, which no event can signal.
    std::thread::sleep(Duration::from_millis(500));
    let lines = fixture.stderr.lock().unwrap().clone();
    assert!(
        !lines.iter().any(|line| line.contains("run.sh")),
        "{lines:?}"
    );
}

/// Another `lsg preview` for the fixture, as a second editor starts it: the process and the
/// address it printed.
fn second_preview(fixture: &Fixture, graph: &Path, extra: &[&str], idle: &str) -> (Child, String) {
    let mut child = fixture
        .command()
        .env("LSG_PREVIEW_IDLE_EXIT_SECONDS", idle)
        .args(extra)
        .arg("--graph")
        .arg(graph)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let line = first_line(&mut child);
    (child, line.trim().to_owned())
}

/// A connection to the preview whose reads fail instead of waiting forever. A read waits
/// longer than the preview holds a reload request.
fn connect(address: &str) -> TcpStream {
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .unwrap();
    stream
}

/// The first line `child` prints, the preview's address, or a failure after 30 seconds.
fn first_line(child: &mut Child) -> String {
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let _ = BufReader::new(stdout).read_line(&mut line);
        let _ = sender.send(line);
    });
    let line = receiver
        .recv_timeout(Duration::from_secs(30))
        .expect("the preview printed no address");
    assert!(
        !line.is_empty(),
        "the preview exited before it printed its address"
    );
    line
}

fn stop(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(unix)]
#[test]
fn two_editors_on_one_garden_share_one_server() {
    let mut fixture = Fixture::new();
    fixture.start();
    let (mut second, address) = second_preview(&fixture, &fixture.garden(), &[], "0.3");
    assert_eq!(address, format!("http://{}/", fixture.address));
    assert_eq!(fixture.sockets().len(), 1);
    let (_, apple) = fixture.open(&fixture.garden().join("pages/Fruit___Apple.md"));
    assert!(apple.contains("<h1>Fruit/Apple</h1>"), "{apple}");
    let (_, pear) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert!(pear.contains("<h1>Pear</h1>"), "{pear}");

    // A save the second editor names reloads the page the first one opened.
    fixture.wait_for_line("revision 1");
    let before = fixture.tag("/Pear/");
    fixture.write("pages/Pear.md", "- A pear, saved by the second editor.\n");
    let path = fixture.garden().join("pages/Pear.md");
    writeln!(second.stdin.as_mut().unwrap(), "{}", path.display()).unwrap();
    let started = Instant::now();
    while fixture.tag("/Pear/") == before {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the page never changed"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let (_, _, body) = fixture.get("/Pear/");
    assert!(
        String::from_utf8(body)
            .unwrap()
            .contains("saved by the second editor")
    );
    stop(second);
}

#[cfg(unix)]
#[test]
fn a_worktree_has_its_own_server() {
    let mut fixture = Fixture::new();
    fixture.start();
    let worktree = fixture.root.join("worktree");
    for name in ["logseq/config.edn", "pages/Pear.md"] {
        fs::create_dir_all(worktree.join(name).parent().unwrap()).unwrap();
        fs::copy(fixture.garden().join(name), worktree.join(name)).unwrap();
    }
    let (other, address) = second_preview(&fixture, &worktree, &[], "0.3");
    assert_ne!(address, format!("http://{}/", fixture.address));
    assert_eq!(fixture.sockets().len(), 2);
    stop(other);
}

#[cfg(unix)]
#[test]
fn the_server_exits_after_its_last_editor_leaves_and_waits_for_one_that_returns() {
    // The server waits this long for an editor to return. A loaded CI runner can take a few
    // seconds to start the second editor, so the wait is longer than the other tests use.
    let idle = "8";
    let mut fixture = Fixture::new();
    let (first, address) = second_preview(&fixture, &fixture.garden(), &[], idle);
    stop(first);
    // An editor that comes back within the wait finds the same server.
    let (again, returned) = second_preview(&fixture, &fixture.garden(), &[], idle);
    assert_eq!(returned, address);
    stop(again);
    // The server removes its socket and then exits, so its port closes a moment after the
    // socket goes. Wait for both.
    let host = address.trim_start_matches("http://").trim_end_matches('/');
    let started = Instant::now();
    loop {
        let sockets = fixture.sockets();
        let answers = TcpStream::connect(host).is_ok();
        if sockets.is_empty() && !answers {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the server never exited: sockets {sockets:?}, port answers: {answers}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    fixture.stop();
}

#[cfg(unix)]
#[test]
fn replaces_a_socket_that_no_server_answers() {
    let mut fixture = Fixture::new();
    fixture.start();
    let socket = fixture.sockets().pop().unwrap();
    fixture.stop();
    // A server that crashed leaves its socket file behind.
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    fixture.start();
    let (_, pear) = fixture.open(&fixture.garden().join("pages/Pear.md"));
    assert!(pear.contains("<h1>Pear</h1>"));
}

#[test]
fn alone_serves_without_a_shared_server() {
    let fixture = Fixture::new();
    let (alone, address) = second_preview(&fixture, &fixture.garden(), &["--alone"], "0.3");
    assert!(address.starts_with("http://127.0.0.1:"), "{address}");
    assert!(fixture.sockets().is_empty());
    stop(alone);
}

#[cfg(unix)]
#[test]
fn an_editor_that_closes_standard_input_ends_its_session() {
    let fixture = Fixture::new();
    let (mut child, _) = second_preview(&fixture, &fixture.garden(), &[], "0.3");
    // An editor that crashed closes the pipe without stopping `lsg preview`.
    drop(child.stdin.take());
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "lsg preview kept running"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "{status}");
    while !fixture.sockets().is_empty() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "the server kept running"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(unix)]
#[test]
fn an_editor_that_joins_after_the_garden_is_prepared_sees_what_preparing_it_said() {
    let mut fixture = Fixture::new();
    fixture.write("pages/One.md", "title:: Shared\n- One page\n");
    fixture.write("pages/Two.md", "title:: Shared\n- Another page\n");
    fixture.start();
    fixture.wait_for_line("left out Shared");
    let mut late = fixture
        .command()
        .arg("--graph")
        .arg(fixture.garden())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    first_line(&mut late);
    let stderr = late.stderr.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let started = Instant::now();
    loop {
        let left = Duration::from_secs(20).saturating_sub(started.elapsed());
        let line = receiver
            .recv_timeout(left)
            .expect("the later editor never heard which title was left out");
        if line.contains("left out Shared") {
            break;
        }
    }
    stop(late);
    fixture.stop();
}
