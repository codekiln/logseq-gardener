//! `textDocument/completion`: page names, blocks, properties, asset files and planning dates
//! for the text at the cursor.
//!
//! The SDK reads what is being typed and ranks the candidates. This module turns each
//! candidate into an item whose text edit replaces the typed text and a closing `]]`, `))` or
//! `)` after the cursor, and whose filter text is the typed text, so a client keeps the
//! server's order. The server tells the SDK the local date, so `[[today`, `[[tomorrow`
//! and `[[yesterday` offer that day's journal, and `SCHEDULED: <` offers the days from today.
//! A block command such as `<query` writes its block as a snippet with the cursor inside,
//! when the client takes snippets. A `/` command that changes the block, such as `/TODO`,
//! removes the typed command and edits the block's first line with `additionalTextEdits`.
//! A block's item carries every line of the block as its documentation. Inside `{{query (`,
//! a filter name's item carries an example as its detail and its meaning as documentation.

use logseq_gardener_sdk::index::{
    Candidate, CandidateKind, CompletionContext, Completions, LineIndex, completion_context_with,
};
use lsp_types::{
    CompletionItem, CompletionItemKind, CompletionItemLabelDetails, CompletionList,
    CompletionOptions, CompletionParams, CompletionTextEdit, Documentation, InsertTextFormat,
    InsertTextMode, MarkupContent, MarkupKind, Range, TextEdit,
};

use crate::clock;
use crate::dispatch::Answer;
use crate::features::{commands, plugins};
use crate::server::Server;

/// The most items one answer holds. A longer list is marked incomplete, so the client asks
/// again as the typed text grows.
pub(crate) const LIMIT: usize = 100;

/// The characters that open a link, a tag, a block reference and a property value, the `/`
/// that ends `../assets/` in a link to an asset file, and the `<` that opens the date after
/// `SCHEDULED:` and `DEADLINE:`.
const TRIGGERS: [&str; 6] = ["[", "#", "(", ":", "/", "<"];

pub(crate) fn options() -> CompletionOptions {
    CompletionOptions {
        trigger_characters: Some(TRIGGERS.iter().map(|&trigger| trigger.to_owned()).collect()),
        ..CompletionOptions::default()
    }
}

pub(crate) fn completion(server: &mut Server, params: CompletionParams) -> Answer<CompletionList> {
    let at = params.text_document_position;
    let uri = at.text_document.uri.as_str();
    // An open buffer's text, also for a buffer the garden holds no file for.
    let text = match (server.session.buffers.get(uri), server.document(uri)) {
        (Some(text), _) => text.as_str(),
        (None, Some(document)) => document.source(),
        (None, None) => return Ok(CompletionList::default()),
    };
    let lines = LineIndex::new(text);
    let offset = server.session.encoding.offset(text, &lines, at.position);
    let Some((_, items)) = items_at(server, uri, text, offset) else {
        return Ok(CompletionList::default());
    };
    // Always incomplete, so the client asks again as the typed text grows: a client that
    // filtered this list itself would compare the next typed text with filter texts that
    // hold the text typed before it.
    Ok(CompletionList {
        is_incomplete: true,
        items,
    })
}

/// The completion items at byte `offset` of `text`, the text of the document at `uri` or an
/// edited copy of it, such as the live view's block editor makes, with the context they
/// answer. `None` where there is no context.
pub(crate) fn items_at(
    server: &Server,
    uri: &str,
    text: &str,
    offset: usize,
) -> Option<(CompletionContext, Vec<CompletionItem>)> {
    let (context, found) = found_at(server, uri, text, offset)?;
    let items = items_of(server, uri, text, offset, &context, found);
    Some((context, items))
}

/// The completion items for `found`, the candidates [`found_at`] gave for `context` at byte
/// `offset` of `text`, with each turned-on plugin's items after them.
pub(crate) fn items_of(
    server: &Server,
    uri: &str,
    text: &str,
    offset: usize,
    context: &CompletionContext,
    found: Completions,
) -> Vec<CompletionItem> {
    let lines = LineIndex::new(text);
    let snippets = server
        .session
        .client
        .text_document
        .as_ref()
        .and_then(|text| text.completion.as_ref())
        .and_then(|completion| completion.completion_item.as_ref())
        .and_then(|item| item.snippet_support)
        .unwrap_or(false);
    // The indent of the line the item replaces text on, which a client adds to each later
    // line of a snippet itself.
    let line_start = text[..context.replace.start]
        .rfind('\n')
        .map_or(0, |at| at + 1);
    let line = &text[line_start..];
    let line_indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
    let position = |offset| server.session.encoding.position(text, &lines, offset);
    let range = Range::new(
        position(context.replace.start),
        position(context.replace.end),
    );
    // Every item's filter text is the typed text, the part of the range before the cursor.
    // A client that filters and sorts the items again, as blink.cmp and VS Code do, then
    // gives every item the same score and keeps the server's order.
    let typed = text
        .get(context.replace.start..offset.max(context.replace.start))
        .unwrap_or("");
    let mut items: Vec<CompletionItem> = found
        .candidates
        .into_iter()
        .enumerate()
        .map(|(rank, mut candidate)| {
            let write = candidate.write_id.take();
            let block_edits = candidate.block_edits.clone();
            let snippets = snippets.then_some(line_indent);
            let mut item = item(candidate, rank, range, typed, snippets);
            // A `/` command that changes the block, such as `/TODO`, edits its first line, and
            // `/Number children` edits each child.
            if !block_edits.is_empty() {
                let edits = block_edits
                    .into_iter()
                    .map(|edit| TextEdit {
                        range: Range::new(position(edit.range.start), position(edit.range.end)),
                        new_text: edit.text,
                    })
                    .collect();
                item.additional_text_edits = Some(edits);
            }
            // A new block id. The item's own edit leaves the typed text as it is, and its
            // command writes the reference and the block's `id::` line once the item is
            // accepted, as Logseq writes `id::` only when a block is chosen. A client that
            // writes the selected item into the line before it is accepted, as blink.cmp
            // does, then never leaves an id there that no block holds, when its menu closes
            // without an accept.
            if let Some(write) = write {
                item.text_edit = Some(CompletionTextEdit::Edit(TextEdit {
                    range: Range::new(range.start, position(offset.max(context.replace.start))),
                    new_text: typed.to_owned(),
                }));
                let reference = commands::TypedReference {
                    uri: uri.to_owned(),
                    start: context.replace.start,
                    typed: typed.to_owned(),
                    tail: text
                        .get(offset.max(context.replace.start)..context.replace.end)
                        .unwrap_or("")
                        .to_owned(),
                };
                item.command = Some(commands::write_block_id_command(&write, Some(reference)));
            }
            item
        })
        .collect();
    // Each turned-on plugin's items come after the server's own.
    let at = plugins::CompletionAt {
        document: server.open_document(uri),
        offset,
        context,
        range,
        typed,
    };
    let added = plugins::completion(server, &at, &items);
    items.extend(added);
    items
}

/// The ranked candidates at byte `offset` of `text`, the text of the document at `uri` or an
/// edited copy of it, with the context they answer, before they become items. `None` where
/// there is no context.
pub(crate) fn found_at(
    server: &Server,
    uri: &str,
    text: &str,
    offset: usize,
) -> Option<(CompletionContext, Completions)> {
    let comma_separated = &server.shared.index.settings().comma_separated_properties;
    let context = completion_context_with(text, offset, comma_separated)?;
    let here = server.session.paths.relative_uri(uri);
    let open = server.open_paths();
    let found = server.shared.index.completions_for(
        &open,
        here.as_deref(),
        Some(clock::now()),
        Some(text),
        &context,
        LIMIT,
    );
    Some((context, found))
}

/// `typed` is the text the range holds before the cursor; `snippets` holds the indent of the
/// cursor's line when the client takes snippets.
fn item(
    candidate: Candidate,
    rank: usize,
    range: Range,
    typed: &str,
    snippets: Option<&str>,
) -> CompletionItem {
    let detail = match (candidate.kind, &candidate.page, candidate.uses) {
        (CandidateKind::BlockCommand | CandidateKind::SlashCommand, ..) => {
            command_detail(&candidate)
        }
        // A query filter's example, such as `(task TODO DOING)`, the first line of its
        // documentation.
        (CandidateKind::QueryFilter, ..) => candidate
            .block_text
            .as_deref()
            .and_then(|text| text.lines().next())
            .map(|line| line.trim_matches('`').to_owned()),
        _ if candidate.day.is_some() => candidate.day.map(|day| day.word().to_owned()),
        (CandidateKind::Alias, Some(page), _) => Some(format!("alias of {page}")),
        (_, Some(page), _) => Some(page.clone()),
        (CandidateKind::Journal, ..) => Some("journal".to_owned()),
        (CandidateKind::Namespace, ..) => Some("namespace".to_owned()),
        (CandidateKind::Linked, ..) => Some("linked, no file yet".to_owned()),
        (CandidateKind::PropertyPage, ..) => Some("property, no file yet".to_owned()),
        (CandidateKind::BuiltIn, ..) => Some("built-in page".to_owned()),
        (CandidateKind::AssetFile, ..) => Some("asset file".to_owned()),
        (_, _, Some(1)) => Some("1 use".to_owned()),
        (_, _, Some(uses)) => Some(format!("{uses} uses")),
        _ => None,
    };
    let (new_text, format) = inserted(&candidate, snippets);
    // A block's every line, which a client shows beside the menu, as LazyVim's blink.cmp
    // does for the selected item, so two blocks whose labels look the same can be told
    // apart, and words matched past the first line can be seen.
    let documentation = candidate.block_text.map(|text| {
        Documentation::MarkupContent(MarkupContent {
            kind: MarkupKind::Markdown,
            value: text,
        })
    });
    CompletionItem {
        label: candidate.label,
        kind: Some(match candidate.kind {
            CandidateKind::Page
            | CandidateKind::Linked
            | CandidateKind::PropertyPage
            | CandidateKind::BuiltIn
            | CandidateKind::AssetFile => CompletionItemKind::FILE,
            CandidateKind::Journal | CandidateKind::Date => CompletionItemKind::EVENT,
            CandidateKind::Namespace => CompletionItemKind::FOLDER,
            CandidateKind::Alias => CompletionItemKind::REFERENCE,
            CandidateKind::Block => CompletionItemKind::TEXT,
            CandidateKind::PropertyKey => CompletionItemKind::PROPERTY,
            CandidateKind::PropertyValue | CandidateKind::QueryValue => CompletionItemKind::VALUE,
            CandidateKind::QueryFilter => CompletionItemKind::KEYWORD,
            CandidateKind::BlockCommand | CandidateKind::SlashCommand => {
                CompletionItemKind::SNIPPET
            }
        }),
        label_details: candidate.page.map(|page| CompletionItemLabelDetails {
            detail: None,
            description: Some(page),
        }),
        detail,
        documentation,
        filter_text: Some(typed.to_owned()),
        // The rank in digits of equal length, so a client that sorts by this text keeps the
        // server's order.
        sort_text: Some(format!("{rank:04}")),
        insert_text_format: (format == InsertTextFormat::SNIPPET).then_some(format),
        // Plain text carries the whole indent of each line, and a snippet only what goes
        // beyond the line's own, which the client adds.
        insert_text_mode: candidate.cursor.map(|_| match format {
            InsertTextFormat::SNIPPET => InsertTextMode::ADJUST_INDENTATION,
            _ => InsertTextMode::AS_IS,
        }),
        text_edit: Some(CompletionTextEdit::Edit(TextEdit { range, new_text })),
        ..CompletionItem::default()
    }
}

/// The first line a `/` or `<` command writes, such as `#+BEGIN_QUERY`, `<ins></ins>`, `TODO`
/// or `SCHEDULED: <2026-12-04 Fri>`. When only white space comes before the cursor, as when
/// `/DOING` writes a logbook after the line, the edit to the block says what the command does.
pub(crate) fn command_detail(candidate: &Candidate) -> Option<String> {
    let cursor = candidate.cursor.unwrap_or(candidate.insert.len());
    let written = if candidate.insert[..cursor].trim().is_empty() {
        candidate
            .block_edits
            .iter()
            .map(|edit| edit.text.as_str())
            .find(|text| !text.trim().is_empty())
            .unwrap_or("")
    } else {
        candidate.insert.as_str()
    };
    written
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_owned)
}

/// The text an item inserts and its format: a snippet that puts the cursor at the
/// candidate's cursor, when the candidate has one and the client takes snippets. When the
/// candidate has a second stop, such as a link's label after its URL, the snippet's `Tab`
/// moves the cursor there and then past the inserted text. A snippet's later lines leave
/// out the line's indent, as a client adds it to each line, as Neovim's `vim.snippet` does.
fn inserted(candidate: &Candidate, snippets: Option<&str>) -> (String, InsertTextFormat) {
    match (candidate.cursor, snippets) {
        (Some(cursor), Some(indent)) => {
            let mut stops = vec![(cursor, "$0")];
            if let Some(second) = candidate.second_stop {
                stops = vec![(cursor, "$1"), (second, "$2")];
            }
            stops.sort_by_key(|&(at, _)| at);
            let mut snippet = String::new();
            let mut from = 0;
            for (at, stop) in stops {
                snippet.push_str(&escape_snippet(&candidate.insert[from..at]));
                snippet.push_str(stop);
                from = at;
            }
            snippet.push_str(&escape_snippet(&candidate.insert[from..]));
            if candidate.second_stop.is_some() {
                snippet.push_str("$0");
            }
            let relative = snippet
                .split('\n')
                .enumerate()
                .map(|(at, line)| match line.strip_prefix(indent) {
                    Some(rest) if at > 0 => rest,
                    _ => line,
                })
                .collect::<Vec<_>>()
                .join("\n");
            (relative, InsertTextFormat::SNIPPET)
        }
        _ => (candidate.insert.clone(), InsertTextFormat::PLAIN_TEXT),
    }
}

/// Text that a snippet inserts as it is written.
fn escape_snippet(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '$' | '}' | '\\') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
