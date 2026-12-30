//! `textDocument/inlayHint`: the first line of the referenced block after each `((uuid))` and
//! each `{{embed ((uuid))}}`, as Logseq shows a block reference by the block's text, and the
//! time a task's logbook records at the end of its first line, as Logseq shows its clock
//! summary.
//!
//! A client asks for a document's hints when that document changes. A hint also changes when
//! the block it shows changes in another document, so after every change to the index
//! [`refresh`] compares the hints of each open document with the ones it had and sends
//! `workspace/inlayHint/refresh` when they differ.

use std::collections::BTreeMap;
use std::path::Path;

use logseq_gardener_sdk::index::SourceRange;
use lsp_types::request::InlayHintRefreshRequest;
use lsp_types::{InlayHint, InlayHintLabel, InlayHintParams, InlayHintTooltip};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn inlay_hint(server: &mut Server, params: InlayHintParams) -> Answer<Vec<InlayHint>> {
    let Some(path) = server
        .session
        .paths
        .relative_uri(params.text_document.uri.as_str())
    else {
        return Ok(Vec::new());
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(Vec::new());
    };
    let range = SourceRange::new(
        server
            .session
            .encoding
            .document_offset(document, params.range.start),
        server
            .session
            .encoding
            .document_offset(document, params.range.end),
    );
    let position = |offset| {
        server
            .session
            .encoding
            .position(document.source(), &document.lines, offset)
    };
    // A client that draws each block embed's lines under it, as `lsg`'s Neovim plugin does,
    // shows the block's first line there.
    let draws_embeds = super::embeds::client_draws_embeds(server);
    let mut hints: Vec<(usize, InlayHint)> = server
        .shared
        .index
        .block_hints(&path, range)
        .into_iter()
        .filter(|hint| !(hint.embed && draws_embeds))
        .map(|hint| (hint.offset, hint_at(position(hint.offset), hint.text, None)))
        .collect();
    hints.extend(
        server
            .shared
            .index
            .clock_summaries(&path, range)
            .into_iter()
            .map(|summary| {
                let tooltip = summary.lines.join("\n");
                (
                    summary.offset,
                    hint_at(position(summary.offset), summary.text, Some(tooltip)),
                )
            }),
    );
    hints.sort_by_key(|(offset, _)| *offset);
    Ok(hints.into_iter().map(|(_, hint)| hint).collect())
}

/// A hint with `label` at `position`, set apart from the text before it.
fn hint_at(position: lsp_types::Position, label: String, tooltip: Option<String>) -> InlayHint {
    InlayHint {
        position,
        label: InlayHintLabel::String(label),
        kind: None,
        text_edits: None,
        tooltip: tooltip.map(InlayHintTooltip::String),
        padding_left: Some(true),
        padding_right: None,
        data: None,
    }
}

/// Ask the client to fetch inlay hints again when the last change to the index changed the
/// hints or the embeds' lines of an open document. A client that draws
/// embeds fetches their lines again when it fetches hints. `edited` is the open document
/// whose text the client just changed; the client fetches that document's hints without
/// being asked, so its hints start no request.
pub(crate) fn refresh(server: &mut Server, edited: Option<&Path>) {
    let mut hints = BTreeMap::new();
    let mut stale = false;
    for path in server
        .session
        .buffers
        .keys()
        .filter_map(|uri| server.session.paths.relative_uri(uri))
    {
        let Some(document) = server.shared.index.document(&path) else {
            continue;
        };
        let whole = SourceRange::new(0, document.source().len());
        let found = (
            server.shared.index.block_hints(&path, whole),
            server.shared.index.embeds(&path, whole),
        );
        let same = match server.session.hints.get(&path) {
            Some(before) => *before == found,
            None => found.0.is_empty() && found.1.is_empty(),
        };
        stale |= !same && edited != Some(path.as_path());
        hints.insert(path, found);
    }
    server.session.hints = hints;
    let supported = server
        .session
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.inlay_hint.as_ref())
        .and_then(|inlay_hint| inlay_hint.refresh_support)
        == Some(true);
    if stale && supported {
        server.request::<InlayHintRefreshRequest>(());
    }
}
