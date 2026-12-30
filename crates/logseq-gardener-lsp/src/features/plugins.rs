//! First-party plugins in the language server: the `:lsg/plugins` key of the garden's
//! `logseq/config.edn` turns on each plugin's server part, and the `lsg/plugins` notification
//! tells the editor which plugins are on and which parts each has.
//!
//! A server part only adds. After the server builds its own completion items, hover and
//! diagnostics, [`completion`], [`hover`] and [`diagnostics`] append what each turned-on part
//! adds, in plugin id order; no part sees another part's results. A part may also answer a
//! command of its own, named by [`FirstParty::command`]. A plugin that is off runs no code
//! here. To give a plugin a server part, add a module below, give its variant
//! [`Part::Server`] in the SDK, and add its arm to each function in this file.

mod page_maturity;
mod podcast_episode;

use logseq_gardener_sdk::first_party::{FirstParty, Part};
use logseq_gardener_sdk::garden_settings::check_first_party;
use logseq_gardener_sdk::index::{CONFIG_PATH, CompletionContext, IndexedDocument};
use lsp_types::{CompletionItem, Diagnostic, MessageType, Range};
use serde_json::{Value, json};

use crate::dispatch::{Answer, failed};
use crate::features::diagnostics;
use crate::server::Server;

/// The notification that lists the turned-on plugins and their parts.
pub(crate) const NOTIFICATION: &str = "lsg/plugins";

/// Read `:lsg/plugins` again, warn about each entry the server cannot use, and send
/// [`NOTIFICATION`]. At `start` the notification always goes out; later only when the list
/// changed, and then every open document gets its diagnostics again, so a part's hints
/// appear or clear.
pub(crate) fn read(server: &mut Server, start: bool) {
    let text =
        std::fs::read_to_string(server.shared.paths.root().join(CONFIG_PATH)).unwrap_or_default();
    let check = check_first_party(&text);
    if !check.problems.is_empty() {
        let mut lines: Vec<String> = check.problems.iter().map(ToString::to_string).collect();
        lines.push(if check.plugins.is_empty() {
            "lsg lsp turned on no plugin.".to_owned()
        } else {
            let names: Vec<String> = check
                .plugins
                .iter()
                .map(|plugin| format!(":{}", plugin.id()))
                .collect();
            format!("lsg lsp turned on the others: {}.", names.join(" "))
        });
        server.show(MessageType::WARNING, &lines.join("\n"));
    }
    let changed = check.plugins != server.shared.plugins;
    server.shared.plugins = check.plugins;
    if start {
        announce(server);
    } else if changed {
        server.each(|server| {
            announce(server);
            diagnostics::republish_open(server);
        });
    }
}

/// Send this session [`NOTIFICATION`] with the turned-on plugins.
pub(crate) fn announce(server: &mut Server) {
    let plugins: Vec<Value> = server
        .shared
        .plugins
        .iter()
        .map(|plugin| {
            let parts: Vec<&str> = plugin.parts().iter().map(|part| part.name()).collect();
            json!({ "id": plugin.id(), "parts": parts })
        })
        .collect();
    server.notify_raw(NOTIFICATION, json!({ "plugins": plugins }));
}

/// The turned-on plugins that have a server part, in id order.
fn server_parts(server: &Server) -> Vec<FirstParty> {
    server
        .shared
        .plugins
        .iter()
        .copied()
        .filter(|plugin| plugin.has(Part::Server))
        .collect()
}

/// What a part needs to add completion items: the document at the cursor, the cursor's byte
/// offset in the buffer's text, what is being typed, the range an item replaces and the typed text.
pub(crate) struct CompletionAt<'a> {
    pub(crate) document: Option<&'a IndexedDocument>,
    pub(crate) offset: usize,
    pub(crate) context: &'a CompletionContext,
    pub(crate) range: Range,
    pub(crate) typed: &'a str,
}

/// The completion items the turned-on parts add after `own`, leaving out an item whose label
/// one of `own` already has, so the menu lists each value once.
pub(crate) fn completion(
    server: &Server,
    at: &CompletionAt<'_>,
    own: &[CompletionItem],
) -> Vec<CompletionItem> {
    let mut added: Vec<CompletionItem> = Vec::new();
    for plugin in server_parts(server) {
        let items = match plugin {
            FirstParty::PageMaturity => page_maturity::completion(at),
            FirstParty::AbletonSet | FirstParty::PodcastEpisode | FirstParty::SequenceHeader => {
                Vec::new()
            }
        };
        for item in items {
            let taken = own
                .iter()
                .chain(&added)
                .any(|other| other.label.eq_ignore_ascii_case(&item.label));
            if !taken {
                added.push(item);
            }
        }
    }
    added
}

/// The Markdown sections the turned-on parts add to the hover at `offset`, each with the
/// range it covers.
pub(crate) fn hover(
    server: &Server,
    document: &IndexedDocument,
    offset: usize,
) -> Vec<(String, Range)> {
    server_parts(server)
        .into_iter()
        .filter_map(|plugin| match plugin {
            FirstParty::PageMaturity => page_maturity::hover(server, document, offset),
            FirstParty::AbletonSet | FirstParty::PodcastEpisode | FirstParty::SequenceHeader => {
                None
            }
        })
        .collect()
}

/// The diagnostics the turned-on parts add to a document's.
pub(crate) fn diagnostics(server: &Server, document: &IndexedDocument) -> Vec<Diagnostic> {
    server_parts(server)
        .into_iter()
        .flat_map(|plugin| match plugin {
            FirstParty::PageMaturity => page_maturity::diagnostics(server, document),
            FirstParty::AbletonSet | FirstParty::PodcastEpisode | FirstParty::SequenceHeader => {
                Vec::new()
            }
        })
        .collect()
}

/// The command names of every plugin with a server part, which the server advertises.
pub(crate) fn command_names() -> Vec<String> {
    FirstParty::ALL
        .into_iter()
        .filter(|plugin| plugin.has(Part::Server))
        .map(FirstParty::command)
        .collect()
}

/// Answer a plugin's command, or `None` when no plugin has a command by that name. A
/// command of a plugin that is off answers with an error.
pub(crate) fn command(
    server: &Server,
    name: &str,
    arguments: &[Value],
) -> Option<Answer<Option<Value>>> {
    let plugin = FirstParty::ALL
        .into_iter()
        .find(|plugin| plugin.has(Part::Server) && plugin.command() == name)?;
    if !server.shared.plugins.contains(&plugin) {
        return Some(Err(failed(format!(
            "{name} belongs to the {id} plugin, which this garden does not turn on. Add :{id} to :lsg/plugins in logseq/config.edn to turn it on.",
            id = plugin.id()
        ))));
    }
    Some(match plugin {
        FirstParty::PageMaturity => page_maturity::command(server, name, arguments),
        FirstParty::PodcastEpisode => podcast_episode::command(server, name, arguments),
        FirstParty::AbletonSet | FirstParty::SequenceHeader => Ok(None),
    })
}
