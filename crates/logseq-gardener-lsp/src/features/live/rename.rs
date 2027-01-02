//! Rename the page the view shows by editing its title, as Logseq 0.10.15's page title does:
//! the browser first asks what a new name would do, so it can ask Logseq's question, and after
//! the person's Yes asks for the rename. Both plan the rename as `textDocument/rename` does,
//! and the rename goes to the editor that holds the page as one `workspace/applyEdit`.
//! https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L311

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use logseq_gardener_sdk::index::{PageId, RenamePlan};
use logseq_gardener_sdk::page_names::lookup_key;
use lsp_server::{RequestId, Response};
use lsp_types::{ApplyWorkspaceEditParams, WorkspaceEdit};
use serde_json::{Value, json};

use super::page_menu::holder;
use crate::features::rename;
use crate::server::{Hub, Server};

/// How long a rename waits for the editor to apply it. An editor loads each file the rename
/// changes, which takes longer than an edit of one line.
const RENAME_DEADLINE: Duration = Duration::from_secs(10);

/// A rename sent to an editor that the editor has not answered yet.
pub(super) struct Renaming {
    session: u32,
    request: RequestId,
    deadline: Instant,
    /// The file and title of the page the browser goes to once the rename lands: the renamed
    /// page, or the page it merged into. `None` when the browser stays where it is.
    to: Option<(PathBuf, String)>,
    /// Whether this rename armed the editor's merge follow-up, which a refusal then disarms.
    merges: bool,
    reply: mpsc::Sender<Value>,
}

impl Renaming {
    pub(super) fn deadline(&self) -> Instant {
        self.deadline
    }

    pub(super) fn session(&self) -> u32 {
        self.session
    }

    pub(super) fn settle(self, result: &str) {
        let mut answer = json!({ "result": result });
        if result == "landed"
            && let Some((path, title)) = self.to
        {
            answer["path"] = json!(path);
            answer["title"] = json!(title);
        }
        let _ = self.reply.send(answer);
    }
}

/// The plan of renaming the page at `path` to `name` and the edit that carries it out, or the
/// reason the rename is refused.
fn planned<'a>(
    server: &'a Server,
    page: &PageId,
    name: &str,
) -> Result<(RenamePlan<'a>, WorkspaceEdit), String> {
    let plan = rename::plan_page(server, page, name)
        .map_err(|refusal| rename::refused(refusal).message)?;
    let edit = rename::workspace_edit(server, &plan).map_err(|error| error.message)?;
    crate::features::sync::check_edit(server, &edit).map_err(|error| error.message)?;
    Ok((plan, edit))
}

/// Whether renaming the page at `path` to `name` merges it into another page, as Logseq asks
/// "merge to it?": the plan merges it into a page with a file, or the name differs from the
/// title in more than letter case and names a page with no file, whose links the plan joins.
fn merges(server: &Server, plan: &RenamePlan, path: &Path, name: &str) -> bool {
    if plan.merges.iter().any(|merge| merge.path == path) {
        return true;
    }
    let key = lookup_key(name.trim());
    let own = server
        .shared
        .index
        .document(path)
        .and_then(|document| document.title.as_deref())
        .map(lookup_key);
    own.as_deref() != Some(key.as_str()) && server.shared.index.has_page_without_file(&key)
}

/// What renaming the page at `path` to `name` would do: `same`, `merge` or `rename`, or the
/// message of a refusal. `closed` when no editor holds the page.
pub(super) fn check(hub: &mut Hub, path: &Path, name: &str) -> Value {
    let Some((session, _)) = holder(hub, path) else {
        return json!({ "result": "closed" });
    };
    let page = PageId::Document(path.into());
    hub.view(session, |server| match planned(server, &page, name) {
        Err(message) => json!({ "result": "refused", "message": message }),
        Ok((plan, _)) => {
            let kind = if plan.is_empty() {
                "same"
            } else if merges(server, &plan, path, name) {
                "merge"
            } else {
                "rename"
            };
            json!({ "result": "landed", "kind": kind })
        }
    })
}

/// Rename the page at `path` to `name` through the editor that holds it. `reply` gets the
/// answer once the editor has applied the edit; the error is the answer to send at once.
pub(super) fn run(
    hub: &mut Hub,
    path: &Path,
    name: &str,
    reply: mpsc::Sender<Value>,
) -> Result<(), Value> {
    let Some((session, _)) = holder(hub, path) else {
        return Err(json!({ "result": "closed" }));
    };
    let page = PageId::Document(path.into());
    send(
        hub,
        session,
        &page,
        Some(path),
        name,
        Follow::Always(path),
        reply,
    )
}

/// Rename the page a plugin names `old` to `name`, as Logseq 0.10.15's `renamePage` runs
/// `rename!` with no question. The name finds the page as `host.getPage` finds it. The editor
/// that holds the page's file applies the rename, or else the editor that leads the view,
/// since the edit reaches every file it changes whether a buffer holds the file or not. The
/// answer names the page to go to only when the renamed page is `shown`, the page the browser
/// shows, whose address the rename takes away.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L578-L579
pub(super) fn plugin(
    hub: &mut Hub,
    old: &str,
    name: &str,
    shown: Option<&Path>,
    reply: mpsc::Sender<Value>,
) -> Result<(), Value> {
    let refused = |message: &str| json!({ "result": "refused", "message": message });
    let Some(found) = super::pages::find(&hub.shared.index, old, crate::clock::today()) else {
        return Err(refused("cannot rename: no page has that name"));
    };
    let (page, path) = match found.file {
        Some(file) => (PageId::Document(file.as_path().into()), Some(file)),
        None => match hub.shared.index.page_id(old) {
            // The name finds a page with a file only through an alias, and Logseq renames the
            // alias's own page, which `lsg` doesn't keep.
            PageId::Document(_) => {
                return Err(refused(
                    "cannot rename: the name is an alias of another page; rename that page",
                ));
            }
            page => (page, None),
        },
    };
    let holder = path.as_deref().and_then(|path| {
        hub.sessions
            .iter()
            .find(|(_, session)| !session.uris_of(path).is_empty())
            .map(|(id, _)| *id)
    });
    let leader = hub
        .shared
        .live
        .as_ref()
        .map(|live| live.leader)
        .filter(|leader| hub.sessions.contains_key(leader));
    let Some(session) = holder
        .or(leader)
        .or_else(|| hub.sessions.keys().next().copied())
    else {
        return Err(json!({ "result": "closed" }));
    };
    let follow = shown.map_or(Follow::Never, Follow::IfMoved);
    send(hub, session, &page, path.as_deref(), name, follow, reply)
}

/// Which page the browser follows after a rename.
#[derive(Clone, Copy)]
enum Follow<'a> {
    /// The renamed page, at this path: the title renames the page the view shows.
    Always(&'a Path),
    /// The page the view shows, at this path, when the rename gives its file a new name or
    /// merges it, such as the renamed page or one of its namespace children.
    IfMoved(&'a Path),
    /// None: the view shows no page of the garden.
    Never,
}

/// The file and title of the page the browser goes to after `plan`, as `follow` says.
fn destination(plan: &RenamePlan, follow: Follow, name: &str) -> Option<(PathBuf, String)> {
    let (shown, always) = match follow {
        Follow::Always(path) => (path, true),
        Follow::IfMoved(path) => (path, false),
        Follow::Never => return None,
    };
    if let Some(merge) = plan.merges.iter().find(|merge| merge.path == shown) {
        return Some((merge.into_path.clone(), merge.into.clone()));
    }
    let document = plan
        .documents
        .iter()
        .find(|document| document.path == shown);
    if !always && document.is_none_or(|document| document.moves.is_empty()) {
        return None;
    }
    let file = document.map_or_else(
        || shown.to_path_buf(),
        |document| document.new_path().into(),
    );
    let title = plan
        .pages
        .iter()
        .find(|page| page.path == shown)
        .map_or_else(|| name.trim().to_owned(), |page| page.to.clone());
    Some((file, title))
}

/// Send the rename of `page`, whose file is at `path` when it has one, to `name` to the editor
/// of `session`. The answer names the page the browser goes to, as `follow` says.
fn send(
    hub: &mut Hub,
    session: u32,
    page: &PageId,
    path: Option<&Path>,
    name: &str,
    follow: Follow,
    reply: mpsc::Sender<Value>,
) -> Result<(), Value> {
    hub.view(session, |server| {
        let (plan, edit) = planned(server, page, name)
            .map_err(|message| json!({ "result": "refused", "message": message }))?;
        if plan.is_empty() {
            return Err(json!({ "result": "same" }));
        }
        let to = destination(&plan, follow, name);
        // The editor that holds the page shows the page a merge went into once the renamed
        // page's file is gone, as after `textDocument/rename`.
        let held = path.filter(|path| !server.session.uris_of(path).is_empty());
        let merge = held.and_then(|path| rename::merge_from(&plan, path));
        let request = server
            .apply_edit(ApplyWorkspaceEditParams {
                label: Some("Rename page".to_owned()),
                edit,
            })
            .map_err(|error| json!({ "result": "refused", "message": error.message }))?;
        let merges = held.is_some();
        if merges {
            server.session.merge = merge;
        }
        let Some(live) = &mut server.shared.live else {
            return Err(json!({ "result": "closed" }));
        };
        live.renames.push(Renaming {
            session,
            request,
            deadline: Instant::now() + RENAME_DEADLINE,
            to,
            merges,
            reply,
        });
        Ok(())
    })
}

/// Settle the rename that `response` answers, if it answers one: `landed` when the editor
/// applied it, and `refused` otherwise. Answers whether it settled one.
pub(super) fn response(server: &mut Server, response: &Response) -> bool {
    let id = server.session.id;
    let Some(live) = &mut server.shared.live else {
        return false;
    };
    let Some(at) = live
        .renames
        .iter()
        .position(|renaming| renaming.session == id && renaming.request == response.id)
    else {
        return false;
    };
    let renaming = live.renames.remove(at);
    let applied = response
        .response_result
        .as_ref()
        .ok()
        .and_then(|result| result.get("applied"))
        .and_then(Value::as_bool);
    if applied == Some(true) {
        // The view prepares the garden again before it names the new page's address.
        super::disk_changed(server);
        renaming.settle("landed");
    } else {
        // The page stays, so no merge waits for its file to go.
        if renaming.merges {
            server.session.merge = None;
        }
        renaming.settle("refused");
    }
    true
}
