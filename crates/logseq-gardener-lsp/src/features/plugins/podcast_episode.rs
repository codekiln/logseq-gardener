//! `podcast-episode`'s server part: `lsg.podcastEpisode`, which answers the recording to play
//! and the time to start at for the line under the cursor, so the Neovim part never reads a
//! timestamp. The SDK's chapter and dialogue rules decide the time, as they decide which
//! timestamps the site turns into controls, and the SDK finds the recording as the site does,
//! resolving a file kept in remote storage through the garden's `asset-mounts.toml`.
//!
//! `public:: false` and namespace selection decide only what gets published, so nothing here
//! reads them.

use logseq_gardener_sdk::garden::parse_document;
use logseq_gardener_sdk::index::{LineIndex, PageId};
use logseq_gardener_sdk::podcast::{
    EPISODE_TYPE, Playable, is_episode, moment_at, playable, recording,
};
use lsp_types::Position;
use serde_json::{Value, json};

use crate::dispatch::{Answer, failed, invalid};
use crate::server::Server;

/// `lsg.podcastEpisode <uri> <position>`: `{ "recording", "seconds", "title", "episode" }`
/// for the line at `position`, or an error that says why the page can't be played.
pub(super) fn command(server: &Server, name: &str, arguments: &[Value]) -> Answer<Option<Value>> {
    let (Some(Value::String(uri)), Some(position)) = (arguments.first(), arguments.get(1)) else {
        return Err(invalid(format!(
            "{name} takes the URI of a page and a position as its arguments"
        )));
    };
    let position: Position = serde_json::from_value(position.clone())
        .map_err(|error| invalid(format!("{name}: the position is not valid: {error}")))?;
    let text = match (server.session.buffers.get(uri), server.open_document(uri)) {
        (Some(text), _) => text.clone(),
        (None, Some(document)) => document.source().to_owned(),
        (None, None) => return Err(failed(format!("{uri} is not a page of this garden."))),
    };
    let Some(page) = server.session.paths.relative_uri(uri) else {
        return Err(failed(format!("{uri} is not a page of this garden.")));
    };
    let parsed = parse_document(&text);
    let resolve = |name: &str| match server.shared.index.page_id(name) {
        PageId::Document(path) => path.display().to_string(),
        other => format!("{other:?}"),
    };
    if !is_episode(&parsed.blocks, resolve) {
        return Err(failed(format!(
            "This page is not a {EPISODE_TYPE}: its logseq-entity:: property doesn't name that type."
        )));
    }
    let Some(found) = recording(&parsed.blocks) else {
        return Err(failed(
            "This episode has no audio embed, such as ![Recording](../assets/full.mp3), under its first heading.",
        ));
    };
    let target =
        match playable(server.session.paths.root(), &page, &found.destination).map_err(failed)? {
            Playable::File(path) => path.display().to_string(),
            Playable::Url(url) => url,
        };
    let offset = server
        .session
        .encoding
        .offset(&text, &LineIndex::new(&text), position);
    let moment = moment_at(&parsed.blocks, offset);
    Ok(Some(json!({
        "recording": target,
        "seconds": moment.seconds,
        "title": moment.title,
        "episode": found.title,
    })))
}
