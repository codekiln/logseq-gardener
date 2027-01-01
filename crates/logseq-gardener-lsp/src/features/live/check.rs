//! A click on a task's checkbox in the browser: planned with the same
//! [`GardenIndex::toggle_task_done`] as `lsg.toggleTaskDone`, sent to the editor behind the
//! page version the browser drew, and settled by that editor's next change, as an edit is.
//!
//! [`GardenIndex::toggle_task_done`]: logseq_gardener_sdk::index::GardenIndex::toggle_task_done

use std::sync::mpsc;
use std::time::Instant;

use lsp_types::TextEdit;
use serde_json::Value;

use super::{EDIT_DEADLINE, Pending, behind, blocks};
use crate::clock;
use crate::features::commands;
use crate::server::Hub;

/// Send the click on the checkbox of the block whose first line is `line`, counted from 1,
/// to the editor that made the version the browser names, or answer why not.
pub(super) fn check(
    hub: &mut Hub,
    path: &std::path::Path,
    line: usize,
    version: i32,
    reply: mpsc::Sender<Value>,
) -> Result<(), &'static str> {
    let (session, uri, buffer_version) = behind(hub, path, version)?;
    if !hub.sessions.contains_key(&session) {
        return Err("stale");
    }
    hub.view(session, |server| {
        let text = server.session.buffers.get(&uri).cloned().ok_or("closed")?;
        // Neovim drops an edit made against an older version, so it is not sent.
        if server.session.versions.get(&uri) != Some(&buffer_version) {
            return Err("stale");
        }
        let own = blocks::own_lines(&text, line).ok_or("stale")?;
        // The planner reads the index's copy of the page, which must be the text the browser
        // drew.
        let document = server.shared.index.document(path).ok_or("stale")?;
        if document.source() != text {
            return Err("stale");
        }
        // Just after the bullet, which only this block's range holds.
        let bullet = own.start + text[own.start..].find('-').ok_or("stale")? + 1;
        let step = server
            .shared
            .index
            .toggle_task_done(path, bullet, clock::now())
            .map_err(|_| "refused")?;
        let edits: Vec<TextEdit> = step
            .edits
            .iter()
            .map(|replacement| TextEdit {
                range: server.session.encoding.range(document, replacement.range),
                new_text: replacement.text.clone(),
            })
            .collect();
        let mut after = text.clone();
        let mut replacements: Vec<_> = step.edits.iter().collect();
        replacements.sort_by_key(|replacement| replacement.range.start);
        for replacement in replacements.iter().rev() {
            after.replace_range(
                replacement.range.start..replacement.range.end,
                &replacement.text,
            );
        }
        // Settled as an edit is: the first line that changes, and the text from there on.
        let change = blocks::change(&text, &after);
        let (confirm, written, end) = blocks::confirmation(&after, change.line, &change.text);
        let label = step.title();
        let request = commands::edit_request(server, &uri, Some(buffer_version), edits, &label)
            .map_err(|_| "refused")?;
        let Some(live) = &mut server.shared.live else {
            return Err("closed");
        };
        live.pending.push(Pending {
            session,
            uri,
            line: u32::try_from(confirm).unwrap_or(u32::MAX),
            written,
            end,
            // The browser hears back the block's own first line.
            focus: Some(
                i64::try_from(line - 1).unwrap_or(i64::MAX)
                    - i64::try_from(confirm).unwrap_or(i64::MAX),
            ),
            caret: None,
            request,
            deadline: Instant::now() + EDIT_DEADLINE,
            reply,
            undo: false,
            clipboard: None,
        });
        Ok(())
    })
}
