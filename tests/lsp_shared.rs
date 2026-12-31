//! One `lsg lsp` server shared by every editor of a garden: the relay, the sessions, the
//! server's exit, and `--alone`.
//!
//! Each test puts its sockets in a runtime folder of its own, so its servers serve only its
//! clients, and its servers exit a second after their last editor leaves.
#![cfg(unix)]

#[path = "lsp/client.rs"]
mod client;

use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

use client::{Client, Garden, Options, Runtime, TIMEOUT};
use serde_json::{Value, json};

const RECIPES: &str = "pages/Recipes.md";

fn status(client: &mut Client) -> Value {
    client.request("lsg/status", Value::Null)
}

fn pid(client: &mut Client) -> u64 {
    status(client)["pid"].as_u64().unwrap()
}

/// Whether a process with this id is running and not yet reaped.
fn running(pid: u64) -> bool {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat"));
    match stat {
        Ok(stat) => !stat.contains(") Z "),
        // Without /proc, as on macOS, ask kill.
        Err(_) => Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .is_ok_and(|status| status.success()),
    }
}

fn wait_for_exit(pid: u64, within: Duration) {
    let deadline = Instant::now() + within;
    while running(pid) {
        assert!(Instant::now() < deadline, "the server {pid} did not exit");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The labels of the completion items at the end of `text` in the buffer at `uri`.
fn completion_labels(client: &mut Client, uri: &str, text: &str) -> Vec<String> {
    let position = client::position_at(text, text.len(), client.utf8);
    let answer = client.request(
        "textDocument/completion",
        json!({"textDocument": {"uri": uri}, "position": position}),
    );
    let items = answer["items"].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .map(|item| item["label"].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn two_editors_share_one_server() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut second = Client::start_shared(&garden, Options::default(), &runtime);
    let one = status(&mut first);
    let two = status(&mut second);
    assert_eq!(one["pid"], two["pid"]);
    assert_eq!(two["shared"], true);
    assert_eq!(two["sessions"], 2);
    assert_eq!(runtime.sockets().len(), 1);
    // A shared server watches the files itself, so no editor is asked to.
    assert_eq!(two["fileWatching"], "server");
    assert!(
        !first
            .server_requests
            .iter()
            .chain(&second.server_requests)
            .any(|request| request["method"] == "client/registerCapability")
    );
    assert_eq!(first.shutdown().code(), Some(0));
    assert_eq!(second.shutdown().code(), Some(0));
}

#[test]
fn two_editors_start_together() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let starts: Vec<_> = (0..2)
        .map(|_| {
            let root = garden.root.clone();
            let folder = runtime.folder.clone();
            std::thread::spawn(move || {
                let runtime = Runtime::at(folder);
                let mut client = Client::start_shared_at(&root, Options::default(), &runtime);
                let pid = pid(&mut client);
                (client, pid)
            })
        })
        .collect();
    let mut started: Vec<(Client, u64)> = starts.into_iter().map(|t| t.join().unwrap()).collect();
    assert_eq!(started[0].1, started[1].1);
    assert_eq!(status(&mut started[0].0)["sessions"], 2);
}

#[test]
fn a_symbolic_link_to_the_garden_shares_its_server() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let link = runtime.folder.join("link-to-garden");
    std::os::unix::fs::symlink(&garden.root, &link).unwrap();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut second = Client::start_shared_at(&link, Options::default(), &runtime);
    assert_eq!(pid(&mut first), pid(&mut second));
    // The second editor's links lead to files under the folder it named.
    let uri = client::path_to_uri(&link.join(RECIPES));
    let text = garden.read(RECIPES);
    second.open(&uri, &text);
    let found = second.request("lsg/occurrence", second.at(&uri, &text, "[[Malus]]", 3));
    assert_eq!(
        found["resolved"]["uri"],
        client::path_to_uri(&link.join("pages/Fruit___Apple.md"))
    );
}

#[test]
fn a_copy_of_the_garden_has_its_own_server() {
    let garden = Garden::copy();
    let worktree = Garden::copy();
    let runtime = Runtime::new();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut second = Client::start_shared(&worktree, Options::default(), &runtime);
    assert_ne!(pid(&mut first), pid(&mut second));
    assert_eq!(runtime.sockets().len(), 2);
}

#[test]
fn another_build_of_lsg_has_its_own_server() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let other = runtime.folder.join("other-lsg");
    // Copy with `cp`, not `fs::copy`: a process that another test forks while this one holds
    // the copy open for writing could keep it open, and Linux then refuses to start it with
    // `Text file busy` (issue #2216). `cp` closes the copy when it exits.
    let copied = Command::new("cp")
        .arg(env!("CARGO_BIN_EXE_lsg"))
        .arg(&other)
        .status()
        .unwrap();
    assert!(copied.success());
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut command = Command::new(&other);
    command.arg("lsp");
    runtime.apply(&mut command);
    let mut second = Client::spawn_command(command, true);
    second.initialize(&garden.root, Options::default()).unwrap();
    second.notify("initialized", json!({}));
    assert_ne!(pid(&mut first), pid(&mut second));
}

#[test]
fn each_editor_answers_from_its_own_unsaved_text() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut second = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    first.open(&uri, &text);
    second.open(&uri, &text);
    status(&mut second);
    let changed = first.replace(&uri, 2, &text, "[[Malus]]", "[[Pear]]");
    let found = first.request("lsg/occurrence", first.at(&uri, &changed, "[[Pear]]", 3));
    assert_eq!(found["target"]["name"], "Pear", "{found}");
    let found = second.request("lsg/occurrence", second.at(&uri, &text, "[[Malus]]", 3));
    assert_eq!(found["target"]["name"], "Malus", "{found}");
    // The second editor's buffer keeps its own diagnostics, hover and folding: a request at
    // its text's positions still finds its own links.
    let found = second.request(
        "lsg/occurrence",
        second.at(&uri, &text, "[[Fruit/Apple]]", 3),
    );
    assert_eq!(found["target"]["name"], "Fruit/Apple", "{found}");
}

#[test]
fn garden_wide_answers_follow_the_latest_change() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut typist = Client::start_shared(&garden, Options::default(), &runtime);
    let mut other = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    typist.open(&uri, &text);
    let typed = typist.replace(&uri, 2, &text, "- Ideas", "- Ideas [[Plum");
    // The page name being typed is not a page yet in the editor that types it.
    let in_typist = {
        let end = typed.find("[[Plum").unwrap() + "[[Plum".len();
        let position = client::position_at(&typed, end, typist.utf8);
        let answer = typist.request(
            "textDocument/completion",
            json!({"textDocument": {"uri": uri}, "position": position}),
        );
        answer["items"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|item| item["label"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(!in_typist.contains(&"Plum".to_owned()), "{in_typist:?}");
    let typed = typist.replace(&uri, 3, &typed, "[[Plum", "[[Plum]]");
    assert!(typed.contains("[[Plum]]"));
    status(&mut typist);
    // Another editor, in another page, finds the name the first one wrote.
    let fruit = garden.uri("pages/Fruit.md");
    let fruit_text = format!("{}\n- [[Pl", garden.read("pages/Fruit.md").trim_end());
    other.open(&fruit, &fruit_text);
    let labels = completion_labels(&mut other, &fruit, &fruit_text);
    assert!(labels.contains(&"Plum".to_owned()), "{labels:?}");
}

#[test]
fn closing_one_editors_buffer_hands_the_index_the_others_text() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut keeper = Client::start_shared(&garden, Options::default(), &runtime);
    let mut closer = Client::start_shared(&garden, Options::default(), &runtime);
    let mut asker = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    keeper.open(&uri, &text);
    closer.open(&uri, &text);
    status(&mut closer);
    keeper.replace(&uri, 2, &text, "[[Malus]]", "[[Pear]]");
    status(&mut keeper);
    // The closer changes the page last, so the index holds its text, without Pear.
    closer.replace(&uri, 2, &text, "- Ideas", "- Plans");
    status(&mut closer);
    let page = "- [[Pear]]\n";
    let scratch = garden.uri("pages/Scratch.md");
    asker.open(&scratch, page);
    let references = |asker: &mut Client| {
        let at = asker.at(&scratch, page, "[[Pear]]", 3);
        let mut params = at;
        params["context"] = json!({"includeDeclaration": false});
        let answer = asker.request("textDocument/references", params);
        answer
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|location| location["uri"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(!references(&mut asker).contains(&uri));
    closer.close(&uri);
    asker.wait_until("references include Recipes", |asker| {
        references(asker).contains(&uri).then_some(())
    });
}

#[test]
fn a_rename_edits_only_its_own_editor() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut renamer = Client::start_shared(&garden, Options::default(), &runtime);
    let mut other = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    renamer.open(&uri, &text);
    other.open(&uri, &text);
    status(&mut other);
    let mut params = renamer.at(&uri, &text, "[[Fruit/Quince]]", 3);
    params["newName"] = json!("Fruit/Cydonia");
    let edit = renamer.request("textDocument/rename", params);
    assert!(!edit.is_null());
    // Another request lets any message the server sent the other editor arrive first.
    status(&mut other);
    assert!(
        !other
            .server_requests
            .iter()
            .any(|request| request["method"] == "workspace/applyEdit")
    );
}

#[test]
fn a_rename_refuses_to_edit_another_editors_unsaved_page() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut renamer = Client::start_shared(&garden, Options::default(), &runtime);
    let mut holder = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    holder.open(&uri, &text);
    holder.replace(&uri, 2, &text, "- Ideas", "- Plans");
    status(&mut holder);
    let apple = garden.uri("pages/Fruit___Apple.md");
    let apple_text = garden.read("pages/Fruit___Apple.md");
    renamer.open(&apple, &apple_text);
    let mut params = renamer.at(&uri, &text, "[[Fruit/Apple]]", 3);
    params["newName"] = json!("Fruit/Malus domestica");
    let error = renamer
        .request_raw("textDocument/rename", params)
        .expect_err("the rename should refuse");
    let message = error["message"].as_str().unwrap_or_default();
    assert!(message.contains("pages/Recipes.md"), "{message}");
    assert!(message.contains("another editor"), "{message}");
    status(&mut holder);
    for client in [&renamer, &holder] {
        assert!(
            !client
                .server_requests
                .iter()
                .any(|request| request["method"] == "workspace/applyEdit")
        );
    }
}

#[test]
fn diagnostics_reach_each_editor() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let mut second = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    first.open(&uri, &text);
    second.open(&uri, &text);
    // The block `…0002` that Recipes embeds lives in Fruit/Apple.
    // Each editor's messages arrive on a connection of its own, so the test waits until
    // the server has handled both opens.
    status(&mut first);
    status(&mut second);
    garden.remove("pages/Fruit___Apple.md");
    for client in [&mut first, &mut second] {
        client.wait_until("the missing block is reported", |client| {
            let published = client.wait_for_notification("textDocument/publishDiagnostics");
            let mentions = published["uri"] == uri
                && published["diagnostics"].as_array().is_some_and(|found| {
                    found.iter().any(|diagnostic| {
                        diagnostic["message"]
                            .as_str()
                            .is_some_and(|message| message.contains("000000000002"))
                    })
                });
            mentions.then_some(())
        });
    }
}

#[test]
fn the_server_exits_after_its_last_editor_leaves() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut client);
    let socket = runtime.sockets().remove(0);
    assert_eq!(client.shutdown().code(), Some(0));
    // It waits a second, as LSG_LSP_IDLE_EXIT_SECONDS says, then exits and removes its
    // socket.
    assert!(running(server));
    wait_for_exit(server, TIMEOUT);
    assert!(!socket.exists());
}

#[test]
fn an_editor_that_returns_within_the_wait_keeps_the_server() {
    let garden = Garden::copy();
    let runtime = Runtime::with_idle(10);
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut client);
    let loaded = status(&mut client)["loadMilliseconds"].clone();
    assert_eq!(client.shutdown().code(), Some(0));
    // fixed-wait: the editor comes back a moment later, well inside the idle time this test sets.
    std::thread::sleep(Duration::from_millis(500));
    let mut again = Client::start_shared(&garden, Options::default(), &runtime);
    let found = status(&mut again);
    assert_eq!(found["pid"].as_u64(), Some(server));
    assert_eq!(
        found["loadMilliseconds"], loaded,
        "the garden was loaded again"
    );
    assert_eq!(found["sessions"], 1);
}

#[test]
fn one_editor_of_two_leaves() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut leaving = Client::start_shared(&garden, Options::default(), &runtime);
    let mut staying = Client::start_shared(&garden, Options::default(), &runtime);
    let uri = garden.uri(RECIPES);
    let text = garden.read(RECIPES);
    leaving.open(&uri, &text);
    leaving.replace(&uri, 2, &text, "[[Malus]]", "[[Plum]]");
    assert_eq!(leaving.shutdown().code(), Some(0));
    let found = staying.wait_until("one session is left", |client| {
        let found = status(client);
        (found["sessions"] == 1).then_some(found)
    });
    assert_eq!(found["openDocuments"], 0);
    // The leaving editor's unsaved text left the index with it.
    staying.open(&uri, &text);
    let found = staying.request("lsg/occurrence", staying.at(&uri, &text, "[[Malus]]", 3));
    assert_eq!(found["target"]["name"], "Malus");
}

#[test]
fn an_editor_closing_without_shutdown_leaves_the_others_working() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let leaving = Client::start_shared(&garden, Options::default(), &runtime);
    let mut staying = Client::start_shared(&garden, Options::default(), &runtime);
    let (status_code, _) = leaving.disconnect();
    assert_eq!(status_code.code(), Some(1));
    staying.wait_until("one session is left", |client| {
        (status(client)["sessions"] == 1).then_some(())
    });
    assert_eq!(staying.shutdown().code(), Some(0));
}

#[test]
fn a_crashed_server_ends_every_editors_session() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut first = Client::start_shared(&garden, Options::default(), &runtime);
    let second = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut first);
    Command::new("kill")
        .args(["-9", &server.to_string()])
        .status()
        .unwrap();
    for client in [first, second] {
        let (status_code, _) = client.disconnect();
        assert_eq!(status_code.code(), Some(1));
    }
    // The next editor finds the socket the crash left, removes it and starts a new server.
    let mut next = Client::start_shared(&garden, Options::default(), &runtime);
    assert_ne!(pid(&mut next), server);
    assert_eq!(runtime.sockets().len(), 1);
}

#[test]
fn a_stale_socket_file_is_replaced() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut client);
    let socket = runtime.sockets().remove(0);
    assert_eq!(client.shutdown().code(), Some(0));
    wait_for_exit(server, TIMEOUT);
    // A socket that nobody listens on, as a server killed before removing it leaves.
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    let mut next = Client::start_shared(&garden, Options::default(), &runtime);
    assert_ne!(pid(&mut next), server);
    assert_eq!(status(&mut next)["sessions"], 1);
}

#[test]
fn a_server_whose_socket_was_removed_exits_after_its_editors() {
    let garden = Garden::copy();
    let runtime = Runtime::with_idle(60);
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut client);
    std::fs::remove_file(runtime.sockets().remove(0)).unwrap();
    // The server exits once it has noticed the removed socket and its last editor has left,
    // in either order, without waiting the idle time.
    assert_eq!(client.shutdown().code(), Some(0));
    wait_for_exit(server, TIMEOUT);
}

#[test]
fn two_editors_alone_have_their_own_servers() {
    let garden = Garden::copy();
    let mut first = Client::start(&garden, Options::default());
    let mut second = Client::start(&garden, Options::default());
    let one = status(&mut first);
    let two = status(&mut second);
    assert_ne!(one["pid"], two["pid"]);
    assert_eq!(one["sessions"], 1);
    assert_eq!(one["shared"], false);
}

#[test]
fn a_folder_in_no_garden_is_refused_as_before() {
    let folder = Garden::empty();
    let runtime = Runtime::new();
    let mut command = Command::new(env!("CARGO_BIN_EXE_lsg"));
    command.arg("lsp");
    runtime.apply(&mut command);
    let mut client = Client::spawn_command(command, true);
    let error = client
        .initialize(&folder.root, Options::default())
        .expect_err("the folder is in no garden");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or_default()
            .contains("not inside a Logseq garden")
    );
    assert!(runtime.sockets().is_empty());
}

#[test]
fn a_shared_server_watches_the_files_itself() {
    let garden = Garden::copy();
    let runtime = Runtime::new();
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let before = status(&mut client)["documents"].as_u64().unwrap();
    garden.write("pages/Plum.md", "- a new page\n");
    client.wait_until("the new page is indexed", |client| {
        (status(client)["documents"].as_u64() == Some(before + 1)).then_some(())
    });
}

#[test]
fn a_runtime_folder_too_deep_for_a_socket_serves_alone_at_once() {
    let garden = Garden::copy();
    let deep = std::env::temp_dir()
        .join(format!("lsg-deep-{}", std::process::id()))
        .join("a".repeat(100));
    fs::create_dir_all(&deep).unwrap();
    let runtime = Runtime::at(deep.clone());
    let started = Instant::now();
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    // clock-bound: a client that waited for a shared server would take the server's
    // START_WAIT, twice this bound, so the bound tells serving at once apart from waiting.
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(status(&mut client)["shared"], false);
    client.shutdown();
    fs::remove_dir_all(deep.parent().unwrap()).unwrap();
}

#[test]
fn a_garden_folder_made_again_gets_a_new_server() {
    let garden = Garden::copy();
    let runtime = Runtime::with_idle(60);
    let mut client = Client::start_shared(&garden, Options::default(), &runtime);
    let server = pid(&mut client);
    assert_eq!(client.shutdown().code(), Some(0));
    // Delete the garden and copy it again at the same path, with one more page, while the
    // server waits for its next editor.
    let moved = garden.root.with_extension("old");
    fs::rename(&garden.root, &moved).unwrap();
    let copied = Command::new("cp")
        .arg("-R")
        .arg(&moved)
        .arg(&garden.root)
        .status()
        .unwrap();
    assert!(copied.success());
    fs::remove_dir_all(&moved).unwrap();
    garden.write("pages/Plum.md", "- a new page\n");
    let mut next = Client::start_shared(&garden, Options::default(), &runtime);
    assert_ne!(pid(&mut next), server);
    assert_eq!(status(&mut next)["shared"], true);
    wait_for_exit(server, TIMEOUT);
}
