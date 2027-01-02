//! `workspace/executeCommand`: `lsg.writeBlockId` writes the `id::` line of a block that a
//! completion item references with a new id, and the reference in place of the typed text,
//! when the item is accepted. `lsg.openJournal` shows the journal of today, tomorrow, yesterday, a
//! date, or the day after or before a document's journal in the editor.
//! `lsg.blockReference` answers with the reference to the block at a position, or to every
//! block of a range, and writes each block's `id::` line when it has none. `lsg.cycleTask` moves the block at a position,
//! or every block of a range, to its next task state, and `lsg.toggleTaskDone` checks or
//! unchecks their tasks, as a click on Logseq's checkbox does, and `lsg.switchTask` swaps them
//! between to do and started, as a click on Logseq's marker switch does. `lsg.setPriority` writes a priority
//! into the block at a position, or into every block of a range, and `lsg.setHeading` sets
//! or takes away their heading. `lsg.toggleNumberList` turns a numbered list on or off for
//! them, as Logseq's `t n` does. `lsg.unlinkedReferences`
//! answers with the blocks of other pages that name a page without linking it.
//! `lsg.scheduledDeadlines` answers with the blocks scheduled or due in the coming days, as
//! Logseq lists them on today's journal. `lsg.nowAndNext` answers with the results of the
//! default queries that Logseq shows below today's journal, NOW and NEXT in a new graph.
//! `lsg.recentJournals` answers with the journals of Logseq's Journals view, newest first,
//! each with its text and its linked references. `lsg.linkedReferences` answers with the
//! blocks that name a page, each with its children as its page holds them, for editing.
//! `lsg.blockReferences` answers with every reference and embed of a block, as its code lens
//! counts them. `lsg.namespacePages` answers with the pages under a page, as its code lens
//! counts them, and `lsg.namespace` with a page's parent and the pages one level under it.
//! `lsg.searchBlocks` answers with the blocks whose text holds typed words, each with its
//! page and parent blocks, as Logseq's search box finds them.
//! `lsg.namespaceFiles` answers with the files of a page and every page under it, for a
//! search of one namespace's text, and `lsg.journalFiles` with the journal files of a range
//! of dates, for a search of one month's or year's journals.
//! `lsg.openPage` shows a page by its name, an alias or the file Logseq would create for
//! it, and `lsg.pageNames` answers with the names that complete a typed page name.
//! `lsg.assetLink` answers with the file in `assets/` and the link Logseq would write for a
//! file pasted into a page, and `lsg.addAsset` copies a file from anywhere on disk into
//! `assets/` and answers with the same link, as Logseq's Upload an asset does. `lsg.links` answers with the range of each Logseq link in a
//! document, in order, for the keys that step between links. `lsg.moveBlocks` moves the
//! block at a position, or the blocks of a range, with their children, to the end of
//! another page. `lsg.pageTitles` answers with the title of each page and journal file, so
//! an editor can show a file by its page name. `lsg.pageGraph` answers with the pages linked
//! to and from a page, as Logseq's Page graph draws them. `lsg.favorites` answers with the
//! pages in `:favorites` in `logseq/config.edn`, as Logseq's left sidebar lists them, and
//! `lsg.toggleFavorite` adds a page to that setting or removes it, as Logseq's
//! `mod+shift+f` does. `lsg.deletePage` moves a page's file to `logseq/.recycle/` and takes
//! the page out of that setting, as Logseq's Delete page does. `lsg.resizeImage` writes the size after an image link, as a drag on
//! the image's edge does in Logseq, or takes it away. `lsg.liveView` starts the live web view
//! and answers with the address of a document's page in it, as [`crate::features::live`] says. `lsg.queryTable` changes a query's table, and `lsg.queryResults`
//! answers with the blocks a query matches, as [`crate::features::queries`] says.

use std::fs;
use std::path::{Path, PathBuf};

use logseq_gardener_sdk::index::{
    BLOCK_SEARCH_LIMIT, BlockIdWrite, CONFIG_PATH, CompletionContext, CompletionKind,
    FavoriteChange, FavoriteEdit, Heading, HeadingStep, ImageSize, LineIndex, NamespaceStart,
    Occurrence, OccurrenceKind, PlacedPage, Priority, PriorityStep, RelativeDay, Replacement,
    SourceRange, Subject, Target, TaskStep, favorite_edit, id_line_edit,
};
use logseq_gardener_sdk::journals::{JournalDate, JournalRange, parse_journal_reference};
use logseq_gardener_sdk::pasted_assets::{pasted_file_name, pasted_link};
use logseq_gardener_sdk::url_safe_names::{unsafe_parts, url_safe_name};
use lsp_types::request::ShowDocument;
use lsp_types::{
    ApplyWorkspaceEditParams, Command, CreateFile, CreateFileOptions, DocumentChangeOperation,
    DocumentChanges, ExecuteCommandOptions, ExecuteCommandParams, Location, MessageType, OneOf,
    OptionalVersionedTextDocumentIdentifier, Position, Range, ResourceOp, ShowDocumentParams,
    TextDocumentEdit, TextDocumentIdentifier, TextEdit, Uri, WorkspaceEdit,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::clock;
use crate::dispatch::{Answer, failed, invalid};
use crate::features::definition::location;
use crate::features::{cards, completion, indent_blocks, live, plugins, queries};
use crate::server::Server;

pub(crate) const WRITE_BLOCK_ID: &str = "lsg.writeBlockId";
pub(crate) const OPEN_JOURNAL: &str = "lsg.openJournal";
pub(crate) const BLOCK_REFERENCE: &str = "lsg.blockReference";
pub(crate) const CYCLE_TASK: &str = "lsg.cycleTask";
pub(crate) const TOGGLE_TASK_DONE: &str = "lsg.toggleTaskDone";
pub(crate) const SWITCH_TASK: &str = "lsg.switchTask";
pub(crate) const SET_PRIORITY: &str = "lsg.setPriority";
pub(crate) const SET_HEADING: &str = "lsg.setHeading";
pub(crate) const TOGGLE_NUMBER_LIST: &str = "lsg.toggleNumberList";
pub(crate) const UNLINKED_REFERENCES: &str = "lsg.unlinkedReferences";
pub(crate) const SCHEDULED_DEADLINES: &str = "lsg.scheduledDeadlines";
pub(crate) const NOW_AND_NEXT: &str = "lsg.nowAndNext";
pub(crate) const RECENT_JOURNALS: &str = "lsg.recentJournals";
pub(crate) const LINKED_REFERENCES: &str = "lsg.linkedReferences";
pub(crate) const NAMESPACE_PAGES: &str = "lsg.namespacePages";
pub(crate) const BLOCK_REFERENCES: &str = "lsg.blockReferences";
pub(crate) const NAMESPACE: &str = "lsg.namespace";
pub(crate) const NAMESPACE_FILES: &str = "lsg.namespaceFiles";
pub(crate) const SEARCH_BLOCKS: &str = "lsg.searchBlocks";
pub(crate) const JOURNAL_FILES: &str = "lsg.journalFiles";
pub(crate) const OPEN_PAGE: &str = "lsg.openPage";
pub(crate) const PAGE_NAMES: &str = "lsg.pageNames";
pub(crate) const ASSET_LINK: &str = "lsg.assetLink";
pub(crate) const ADD_ASSET: &str = "lsg.addAsset";
pub(crate) const LINKS: &str = "lsg.links";
pub(crate) const MOVE_BLOCKS: &str = "lsg.moveBlocks";
pub(crate) const PAGE_TITLES: &str = "lsg.pageTitles";
pub(crate) const PAGE_GRAPH: &str = "lsg.pageGraph";
pub(crate) const HOME: &str = "lsg.home";
pub(crate) const FAVORITES: &str = "lsg.favorites";
pub(crate) const TOGGLE_FAVORITE: &str = "lsg.toggleFavorite";
pub(crate) const RESIZE_IMAGE: &str = "lsg.resizeImage";
pub(crate) const DELETE_PAGE: &str = "lsg.deletePage";

pub(crate) fn options() -> ExecuteCommandOptions {
    ExecuteCommandOptions {
        commands: vec![
            WRITE_BLOCK_ID.to_owned(),
            OPEN_JOURNAL.to_owned(),
            BLOCK_REFERENCE.to_owned(),
            CYCLE_TASK.to_owned(),
            TOGGLE_TASK_DONE.to_owned(),
            SWITCH_TASK.to_owned(),
            SET_PRIORITY.to_owned(),
            SET_HEADING.to_owned(),
            TOGGLE_NUMBER_LIST.to_owned(),
            UNLINKED_REFERENCES.to_owned(),
            SCHEDULED_DEADLINES.to_owned(),
            NOW_AND_NEXT.to_owned(),
            RECENT_JOURNALS.to_owned(),
            LINKED_REFERENCES.to_owned(),
            NAMESPACE_PAGES.to_owned(),
            BLOCK_REFERENCES.to_owned(),
            NAMESPACE.to_owned(),
            NAMESPACE_FILES.to_owned(),
            SEARCH_BLOCKS.to_owned(),
            JOURNAL_FILES.to_owned(),
            OPEN_PAGE.to_owned(),
            PAGE_NAMES.to_owned(),
            ASSET_LINK.to_owned(),
            ADD_ASSET.to_owned(),
            LINKS.to_owned(),
            MOVE_BLOCKS.to_owned(),
            PAGE_TITLES.to_owned(),
            PAGE_GRAPH.to_owned(),
            HOME.to_owned(),
            FAVORITES.to_owned(),
            TOGGLE_FAVORITE.to_owned(),
            DELETE_PAGE.to_owned(),
            RESIZE_IMAGE.to_owned(),
            indent_blocks::INDENT_BLOCKS.to_owned(),
            live::LIVE_VIEW.to_owned(),
            live::LIVE_FOLLOW.to_owned(),
            live::LIVE_CURSOR.to_owned(),
            live::LIVE_ZOOM.to_owned(),
            queries::QUERY_TABLE.to_owned(),
            queries::QUERY_RESULTS.to_owned(),
            cards::CARD_DECKS.to_owned(),
            cards::DECK_CARDS.to_owned(),
            cards::SCORE_CARD.to_owned(),
            cards::RESET_CARD.to_owned(),
            cards::WRITE_REVIEW_SUMMARY.to_owned(),
        ]
        .into_iter()
        .chain(plugins::command_names())
        .collect(),
        ..ExecuteCommandOptions::default()
    }
}

/// The argument of `lsg.writeBlockId`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WriteBlockId {
    /// The block's file, relative to the garden root.
    path: PathBuf,
    block_start: usize,
    first_line: String,
    id: String,
    /// The typed text the reference replaces. Without it, only the `id::` line is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reference: Option<TypedReference>,
}

/// Where a completion item found the text typed after `((`, which the reference replaces.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypedReference {
    /// The document being completed.
    pub(crate) uri: String,
    /// The offset just after `((`.
    pub(crate) start: usize,
    /// The text typed after `((`, up to the cursor.
    pub(crate) typed: String,
    /// The text after the cursor that completion replaces too, such as the rest of the
    /// name and the closing `))`.
    #[serde(default)]
    pub(crate) tail: String,
}

/// The command a completion item carries to write a new id: the block's `id::` line, and
/// the reference in place of the typed text when `reference` is given.
pub(crate) fn write_block_id_command(
    write: &BlockIdWrite,
    reference: Option<TypedReference>,
) -> Command {
    let argument = WriteBlockId {
        path: write.path.clone(),
        block_start: write.block_start,
        first_line: write.first_line.clone(),
        id: write.id.clone(),
        reference,
    };
    Command {
        title: "Write the block id".to_owned(),
        command: WRITE_BLOCK_ID.to_owned(),
        arguments: serde_json::to_value(argument).ok().map(|value| vec![value]),
    }
}

pub(crate) fn execute_command(
    server: &mut Server,
    params: ExecuteCommandParams,
) -> Answer<Option<Value>> {
    match params.command.as_str() {
        WRITE_BLOCK_ID => write_block_id(server, params.arguments),
        OPEN_JOURNAL => open_journal(server, params.arguments),
        BLOCK_REFERENCE => block_reference(server, params.arguments),
        CYCLE_TASK => cycle_task(server, params.arguments, CYCLE_TASK),
        TOGGLE_TASK_DONE => cycle_task(server, params.arguments, TOGGLE_TASK_DONE),
        SWITCH_TASK => cycle_task(server, params.arguments, SWITCH_TASK),
        SET_PRIORITY => set_priority(server, params.arguments),
        SET_HEADING => set_heading(server, params.arguments),
        TOGGLE_NUMBER_LIST => toggle_number_list(server, params.arguments),
        UNLINKED_REFERENCES => unlinked_references(server, params.arguments),
        SCHEDULED_DEADLINES => scheduled_deadlines(server, params.arguments),
        NOW_AND_NEXT => now_and_next(server, params.arguments),
        RECENT_JOURNALS => recent_journals(server, params.arguments),
        LINKED_REFERENCES => linked_references(server, params.arguments),
        NAMESPACE_PAGES => namespace_pages(server, params.arguments),
        BLOCK_REFERENCES => block_references(server, params.arguments),
        NAMESPACE => namespace(server, params.arguments),
        NAMESPACE_FILES => namespace_files(server, params.arguments),
        SEARCH_BLOCKS => search_blocks(server, params.arguments),
        JOURNAL_FILES => journal_files(server, params.arguments),
        OPEN_PAGE => open_page(server, params.arguments),
        PAGE_NAMES => page_names(server, params.arguments),
        ASSET_LINK => asset_link(server, params.arguments),
        ADD_ASSET => add_asset(server, params.arguments),
        LINKS => links(server, params.arguments),
        MOVE_BLOCKS => move_blocks(server, params.arguments),
        PAGE_TITLES => Ok(Some(page_titles(server))),
        PAGE_GRAPH => page_graph(server, params.arguments),
        HOME => Ok(Some(home(server))),
        FAVORITES => favorites(server, params.arguments),
        TOGGLE_FAVORITE => toggle_favorite(server, params.arguments),
        DELETE_PAGE => delete_page(server, params.arguments),
        RESIZE_IMAGE => resize_image(server, params.arguments),
        indent_blocks::INDENT_BLOCKS => indent_blocks::indent_blocks(server, params.arguments),
        live::LIVE_VIEW => live::live_view(server, params.arguments),
        live::LIVE_FOLLOW => live::live_follow(server, params.arguments),
        live::LIVE_CURSOR => live::live_cursor(server, params.arguments),
        live::LIVE_ZOOM => live::live_zoom(server, params.arguments),
        queries::QUERY_TABLE => queries::query_table(server, params.arguments),
        queries::QUERY_RESULTS => queries::query_results(server, params.arguments),
        cards::CARD_DECKS => cards::card_decks(server, params.arguments),
        cards::DECK_CARDS => cards::deck_cards(server, params.arguments),
        cards::SCORE_CARD => cards::score_card_command(server, params.arguments),
        cards::RESET_CARD => cards::reset_card_command(server, params.arguments),
        cards::WRITE_REVIEW_SUMMARY => {
            cards::write_review_summary_command(server, params.arguments)
        }
        command => plugins::command(server, command, &params.arguments)
            .unwrap_or_else(|| Err(invalid(format!("lsg lsp has no command {command}")))),
    }
}

/// The range of each Logseq link in the document at a URI, in document order: each page
/// reference, tag, block reference and page a property value names, and the reference
/// inside `{{embed …}}` and inside the parentheses of `[label](…)`, the same text the `ar`
/// text object selects. A link inside another link is left out, so `[[Fruit [[Apple]]]]`
/// is one link. A block's own `id::` value, property keys and planning dates are not links
/// on the page, and the parse already leaves out code. A URI outside the garden gets an
/// empty list.
fn links(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{LINKS} takes the URI of a document as its argument"
        )));
    };
    let Some(path) = server.session.paths.relative_uri(uri) else {
        return Ok(Some(json!([])));
    };
    let Some(document) = server.shared.index.document(&path) else {
        return Ok(Some(json!([])));
    };
    let source = document.source();
    let mut found: Vec<SourceRange> = document
        .occurrences
        .iter()
        .filter_map(|occurrence| match occurrence.kind {
            OccurrenceKind::PropertyKey | OccurrenceKind::BlockId => None,
            OccurrenceKind::Tag | OccurrenceKind::PropertyValue => Some(occurrence.range),
            OccurrenceKind::PageLink
            | OccurrenceKind::BlockReference
            | OccurrenceKind::PageEmbed
            | OccurrenceKind::BlockEmbed => Some(reference_inside(source, occurrence)),
        })
        .collect();
    found.sort_by_key(|range| (range.start, std::cmp::Reverse(range.end)));
    let mut outer: Vec<SourceRange> = Vec::with_capacity(found.len());
    for range in found {
        if outer.last().is_none_or(|last| range.start >= last.end) {
            outer.push(range);
        }
    }
    let ranges: Vec<Range> = outer
        .into_iter()
        .map(|range| server.session.encoding.range(document, range))
        .collect();
    Ok(Some(json!(ranges)))
}

/// The `[[Page]]` or `((id))` of an occurrence: its whole range for a plain reference, and
/// the brackets around its name for an embed or a labelled link.
fn reference_inside(source: &str, occurrence: &Occurrence) -> SourceRange {
    let whole = occurrence.range;
    let name = occurrence.name_range;
    let text = &source[whole.start..whole.end];
    if text.starts_with("[[") || text.starts_with("((") {
        return whole;
    }
    let (Some(start), Some(end)) = (name.start.checked_sub(2), name.end.checked_add(2)) else {
        return whole;
    };
    let inside = source.get(start..end).unwrap_or_default();
    let bracketed = (inside.starts_with("[[") && inside.ends_with("]]"))
        || (inside.starts_with("((") && inside.ends_with("))"));
    if bracketed && whole.start <= start && end <= whole.end {
        SourceRange { start, end }
    } else {
        whole
    }
}

/// The argument of `lsg.pageGraph`: a text document and whether to add the journals that
/// only name the page.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageGraphArgument {
    text_document: TextDocumentIdentifier,
    #[serde(default)]
    journals: bool,
}

/// Answer with the page's `name` and its `pages`: each page linked to or from it, as
/// Logseq's Page graph draws them, with `name`, the `uri` of its file or of the file Logseq
/// would create, `exists`, and `to`, `from`, `tag` and `journal`. A document outside the
/// garden gets null. Writes nothing.
fn page_graph(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: PageGraphArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{PAGE_GRAPH} takes one argument with textDocument and journals"
            ))
        })?;
    let Some(path) = server
        .session
        .paths
        .relative_uri(argument.text_document.uri.as_str())
    else {
        return Ok(Some(Value::Null));
    };
    let Some(graph) =
        server
            .shared
            .index
            .page_graph(&mut server.shared.queries, &path, argument.journals)
    else {
        return Ok(Some(Value::Null));
    };
    let pages: Vec<Value> = graph
        .pages
        .iter()
        .map(|page| {
            json!({
                "name": page.name,
                "uri": server.session.paths.uri(&page.path),
                "exists": page.exists,
                "to": page.to,
                "from": page.from,
                "tag": page.tag,
                "journal": page.journal,
            })
        })
        .collect();
    Ok(Some(json!({ "name": graph.name, "pages": pages })))
}

/// The argument of `lsg.favorites` and `lsg.toggleFavorite`: the document of the page.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FavoriteArgument {
    text_document: Option<TextDocumentIdentifier>,
}

fn favorite_argument(command: &str, arguments: Vec<Value>) -> Answer<FavoriteArgument> {
    match arguments.into_iter().next() {
        None => Ok(FavoriteArgument::default()),
        Some(value) => serde_json::from_value(value)
            .map_err(|_| invalid(format!("{command} takes one argument with textDocument"))),
    }
}

/// The text of `logseq/config.edn`: the editor's buffer when the editor has it open, or else
/// the file.
pub(crate) fn config_text(server: &Server) -> Answer<(String, Option<(String, i32)>)> {
    let path = Path::new(CONFIG_PATH);
    if let Some((uri, version)) = open_buffer(server, path)
        && let Some(text) = server.session.buffers.get(&uri)
    {
        return Ok((text.clone(), Some((uri, version))));
    }
    fs::read_to_string(server.session.paths.root().join(path))
        .map(|text| (text, None))
        .map_err(|error| failed(format!("cannot read {CONFIG_PATH}: {error}")))
}

/// The title of the page at a document's URI, or `None` for a document outside the garden.
fn document_title(server: &Server, document: Option<&TextDocumentIdentifier>) -> Option<String> {
    let path = server.session.paths.relative_uri(document?.uri.as_str())?;
    server.shared.index.document(&path)?.title.clone()
}

/// Whether `:favorites` in `config` holds `name`, without regard to letter case, as Logseq's
/// `toggle-favorite!` compares them.
pub(crate) fn is_favorite(config: &str, name: &str) -> bool {
    favorite_edit(config, name).is_ok_and(|edit| edit.change == FavoriteChange::Removed)
}

/// Answer with the favorites, as Logseq's left sidebar lists them: `pages`, each with its
/// `name`, the `uri` of its file or of the file Logseq would create, and `exists`. With a
/// text document, `page` gives the document's page `name` and whether it is a `favorite`,
/// or is null for a document outside the garden. Writes nothing.
fn favorites(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument = favorite_argument(FAVORITES, arguments)?;
    let (config, _) = config_text(server)?;
    let pages: Vec<Value> = server
        .shared
        .index
        .favorites(&config)
        .into_iter()
        .map(|page| {
            json!({
                "name": page.name,
                "uri": server.session.paths.uri(&page.path),
                "exists": page.exists,
            })
        })
        .collect();
    let page = document_title(server, argument.text_document.as_ref())
        .map(|name| json!({ "name": name, "favorite": is_favorite(&config, &name) }));
    Ok(Some(json!({ "pages": pages, "page": page })))
}

/// Add the page of a text document to `:favorites` in `logseq/config.edn`, or take it out
/// when the setting already holds it, and answer with the page's `name` and whether it is
/// now a `favorite`. The edit goes to the editor, which applies it to the file or to its
/// open buffer.
fn toggle_favorite(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument = favorite_argument(TOGGLE_FAVORITE, arguments)?;
    let Some(name) = document_title(server, argument.text_document.as_ref()) else {
        return Err(invalid(format!(
            "{TOGGLE_FAVORITE} takes the document of a page of the garden"
        )));
    };
    let (config, open) = config_text(server)?;
    let edit = favorite_edit(&config, &name)
        .map_err(|refusal| failed(format!("cannot change the favorites: {refusal}")))?;
    send_favorite_edit(server, &config, open, &edit)?;
    Ok(Some(json!({
        "name": name,
        "favorite": edit.change == FavoriteChange::Added,
    })))
}

/// Send the editor `edit` of the `:favorites` in `config`, the text of `logseq/config.edn`,
/// to its open buffer when `open` names one, or else to the file.
fn send_favorite_edit(
    server: &mut Server,
    config: &str,
    open: Option<(String, i32)>,
    edit: &FavoriteEdit,
) -> Answer<()> {
    let lines = LineIndex::new(config);
    let edits = edit
        .replacements
        .iter()
        .map(|replacement| TextEdit {
            range: Range::new(
                server
                    .session
                    .encoding
                    .position(config, &lines, replacement.range.start),
                server
                    .session
                    .encoding
                    .position(config, &lines, replacement.range.end),
            ),
            new_text: replacement.text.clone(),
        })
        .collect();
    let (uri, version) = match open {
        Some((uri, version)) => (uri, Some(version)),
        None => (server.session.paths.uri(Path::new(CONFIG_PATH)), None),
    };
    send_edits(server, &uri, version, edits, "")
}

/// The folder where Logseq's desktop app moves the file of a deleted page.
const RECYCLE_FOLDER: &str = "logseq/.recycle";

/// Where Logseq's desktop app moves the file at `path` when it deletes the page: the path in
/// the garden, each `/` turned into `_`, in `logseq/.recycle/`.
/// https://github.com/logseq/logseq/blob/0.10.15/src/electron/electron/handler.cljs
fn recycled_path(path: &Path) -> PathBuf {
    let name = path.to_string_lossy().replace(['/', '\\'], "_");
    Path::new(RECYCLE_FOLDER).join(name)
}

/// Delete the page of a text document, as Logseq's Delete page does: move its file to
/// `logseq/.recycle/` and take the page out of `:favorites`, and answer with the page's
/// `name`, the `recycled` path or null for a page with no file, and whether it was
/// `unfavorited`. Links to the page stay. Logseq offers no Delete page on Contents.
/// https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L352-L385
fn delete_page(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument = favorite_argument(DELETE_PAGE, arguments)?;
    let path = argument
        .text_document
        .as_ref()
        .and_then(|document| server.session.paths.relative_uri(document.uri.as_str()));
    let (Some(path), Some(name)) = (
        path,
        document_title(server, argument.text_document.as_ref()),
    ) else {
        return Err(invalid(format!(
            "{DELETE_PAGE} takes the document of a page of the garden"
        )));
    };
    if name.eq_ignore_ascii_case("contents") {
        return Err(failed("Logseq doesn't delete the Contents page".to_owned()));
    }
    // Plan the favorites' edit before the file moves, so a `logseq/config.edn` that can't be
    // read stops the delete with nothing changed. A `:favorites` that doesn't parse is left
    // as it is, as it can't name the page.
    let (config, open) = config_text(server)?;
    let unfavorite = match favorite_edit(&config, &name) {
        Ok(edit) if edit.change == FavoriteChange::Removed => Some(edit),
        _ => None,
    };
    let root = server.session.paths.root().to_path_buf();
    let recycled = if root.join(&path).is_file() {
        let to = recycled_path(&path);
        fs::create_dir_all(root.join(RECYCLE_FOLDER))
            .and_then(|()| fs::rename(root.join(&path), root.join(&to)))
            .map_err(|error| {
                failed(format!(
                    "cannot move {} to {}: {error}",
                    path.display(),
                    to.display()
                ))
            })?;
        Some(to)
    } else {
        None
    };
    if let Some(edit) = &unfavorite {
        send_favorite_edit(server, &config, open, edit)?;
    }
    Ok(Some(json!({
        "name": name,
        "recycled": recycled.map(|path| path.to_string_lossy().into_owned()),
        "unfavorited": unfavorite.is_some(),
    })))
}

/// The pages under the page at a URI, each as its `name`, the `uri` of its file or of the
/// file Logseq would create, the start of that file as `range`, and whether the file
/// `exists`, so a client can read each as a location. A URI outside the garden, or of a page
/// with nothing under it, gets an empty list.
fn namespace_pages(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{NAMESPACE_PAGES} takes the URI of a page as its argument"
        )));
    };
    let Some(path) = server.session.paths.relative_uri(uri) else {
        return Ok(Some(json!([])));
    };
    let Some(lens) = server.shared.index.namespace_lens(&path) else {
        return Ok(Some(json!([])));
    };
    let start = Range::new(Position::new(0, 0), Position::new(0, 0));
    let pages: Vec<Value> = lens
        .pages
        .iter()
        .map(|page| {
            json!({
                "name": page.name,
                "uri": server.session.paths.uri(&page.path),
                "range": start,
                "exists": page.exists,
            })
        })
        .collect();
    Ok(Some(Value::Array(pages)))
}

/// The argument of `lsg.namespace`: a page name or a text document.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NamespaceArgument {
    name: Option<String>,
    text_document: Option<TextDocumentIdentifier>,
}

/// Answer with a page's `name`, its namespace `parent` or null, and its `children`, the
/// pages one level under it, as Logseq's Hierarchy places the page. Each page carries
/// `name`, the `uri` of its file or of the file Logseq would create, and `exists`; each
/// child also carries `under`, the number of pages below it. A page named by its first
/// namespaced alias takes that alias's place. A journal, a document outside the garden and
/// a name the garden does not know get null. Writes nothing.
fn namespace(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: NamespaceArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{NAMESPACE} takes one argument with name or textDocument"
            ))
        })?;
    let name = match (argument.name, argument.text_document) {
        (Some(name), _) => Some(name),
        (None, Some(document)) => server
            .session
            .paths
            .relative_uri(document.uri.as_str())
            .and_then(|path| server.shared.index.document(&path))
            .filter(|document| document.journal.is_none())
            .and_then(|document| document.title.clone()),
        (None, None) => {
            return Err(invalid(format!(
                "{NAMESPACE} takes a name or a textDocument"
            )));
        }
    };
    let Some(place) = name.and_then(|name| server.shared.index.namespace_place(&name)) else {
        return Ok(Some(Value::Null));
    };
    let page = |page: &PlacedPage| {
        json!({
            "name": page.name,
            "uri": server.session.paths.uri(&page.path),
            "exists": page.exists,
        })
    };
    let children: Vec<Value> = place
        .children
        .iter()
        .map(|child| {
            let mut answer = page(&child.page);
            answer["under"] = json!(child.under);
            answer
        })
        .collect();
    Ok(Some(json!({
        "name": place.page.name,
        "uri": server.session.paths.uri(&place.page.path),
        "exists": place.page.exists,
        "parent": place.parent.as_ref().map(page),
        "children": children,
    })))
}

/// The argument of `lsg.searchBlocks`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchBlocksArgument {
    query: String,
    /// The page the search starts from, whose blocks come first.
    text_document: Option<TextDocumentIdentifier>,
}

/// The blocks whose text holds every typed word, at most [`BLOCK_SEARCH_LIMIT`] as Logseq's
/// search box shows, the current page's first. Each has the range of its first line, its
/// page, the first line of each block above it, its text without the properties Logseq
/// hides, and whether it is on the current page.
fn search_blocks(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: SearchBlocksArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| invalid(format!("{SEARCH_BLOCKS} takes one argument with a query")))?;
    let current = argument
        .text_document
        .and_then(|document| server.session.paths.relative_uri(document.uri.as_str()));
    let found =
        server
            .shared
            .index
            .search_blocks(&argument.query, BLOCK_SEARCH_LIMIT, current.as_deref());
    let blocks: Vec<Value> = found
        .into_iter()
        .filter_map(|block| {
            let source = server.shared.index.document(&block.path)?.source();
            let end = source[block.start..]
                .find('\n')
                .map_or(source.len(), |at| block.start + at);
            let location = location(
                server,
                &block.path,
                SourceRange {
                    start: block.start,
                    end,
                },
            )?;
            Some(json!({
                "uri": location.uri,
                "range": location.range,
                "page": block.page,
                "parents": block.parents,
                "text": block.text,
                "currentPage": block.current_page,
            }))
        })
        .collect();
    Ok(Some(Value::Array(blocks)))
}

/// The argument of `lsg.namespaceFiles`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NamespaceFilesArgument {
    name: Option<String>,
    text_document: Option<TextDocumentIdentifier>,
    #[serde(default)]
    up: usize,
}

/// Find the page from `name`, or the page `textDocument` holds, go `up` levels above it,
/// and answer with that namespace's files: the namespace page's own file, then each file
/// under it. Null for a journal, a document with no title, or a document outside the garden.
fn namespace_files(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: NamespaceFilesArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{NAMESPACE_FILES} takes one argument with a name or a textDocument"
            ))
        })?;
    let path = match (&argument.name, &argument.text_document) {
        (Some(_), _) => None,
        (None, Some(document)) => match server.session.paths.relative_uri(document.uri.as_str()) {
            Some(path) => Some(path),
            None => return Ok(Some(Value::Null)),
        },
        (None, None) => return Ok(Some(Value::Null)),
    };
    let start = match (&argument.name, &path) {
        (Some(name), _) => NamespaceStart::Name(name),
        (None, Some(path)) => NamespaceStart::Document(path),
        (None, None) => return Ok(Some(Value::Null)),
    };
    let Some(found) = server.shared.index.namespace_files(start, argument.up) else {
        return Ok(Some(Value::Null));
    };
    let files: Vec<String> = found
        .paths
        .iter()
        .map(|path| server.session.paths.uri(path).to_string())
        .collect();
    Ok(Some(json!({ "name": found.name, "files": files })))
}

/// The argument of `lsg.journalFiles`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct JournalFilesArgument {
    range: Option<String>,
    text_document: Option<TextDocumentIdentifier>,
    #[serde(default)]
    up: usize,
}

/// Answer with the journal files of a `range` of dates, such as `2026-12`, or of the month
/// of the journal `textDocument` holds, its year with `up` 1, or every journal with `up` 2
/// or more, newest first. Null for text that is not a range, a document that is not a
/// journal, or a missing argument.
fn journal_files(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: JournalFilesArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{JOURNAL_FILES} takes one argument with a range or a textDocument"
            ))
        })?;
    let (name, range) = match (&argument.range, &argument.text_document) {
        (Some(text), _) => match JournalRange::parse(text) {
            Some(range) => (format!("journals {}", text.trim()), range),
            None => return Ok(Some(Value::Null)),
        },
        (None, Some(document)) => {
            let Some(date) = server
                .session
                .paths
                .relative_uri(document.uri.as_str())
                .and_then(|path| server.shared.index.document(&path))
                .and_then(|document| document.journal)
            else {
                return Ok(Some(Value::Null));
            };
            match argument.up {
                0 => (
                    format!("journals {}-{:02}", date.year(), date.month()),
                    JournalRange::month_of(date),
                ),
                1 => (
                    format!("journals {}", date.year()),
                    JournalRange::year_of(date),
                ),
                _ => ("journals".to_owned(), JournalRange::all()),
            }
        }
        (None, None) => return Ok(Some(Value::Null)),
    };
    let files: Vec<String> = server
        .shared
        .index
        .journal_files(range)
        .iter()
        .map(|path| server.session.paths.uri(path).to_string())
        .collect();
    Ok(Some(json!({ "name": name, "files": files })))
}

/// Answer with `titles`, the title of each page and journal file of the garden by its URI:
/// the title Logseq shows for the page, from its `title::` or its file name, and a
/// journal's date in the garden's `:journal/page-title-format`. A file with no title, such
/// as a journal whose file name is not a date, is left out. Takes no argument and writes
/// nothing.
fn page_titles(server: &Server) -> Value {
    let titles: serde_json::Map<String, Value> = server
        .shared
        .index
        .documents()
        .filter_map(|document| {
            let title = document.title.as_ref()?;
            let uri = server.session.paths.uri(&document.document.relative_path);
            Some((uri, json!(title)))
        })
        .collect();
    json!({ "titles": titles })
}

/// The location of the first mention in each block of another page that names the page at a
/// URI without a link, as Logseq lists the page's unlinked references. A URI outside the
/// garden, or of a page with no file, gets an empty list.
fn unlinked_references(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{UNLINKED_REFERENCES} takes the URI of a page as its argument"
        )));
    };
    let Some(path) = server.session.paths.relative_uri(uri) else {
        return Ok(Some(json!([])));
    };
    let locations: Vec<Location> = server
        .shared
        .index
        .unlinked_references(&path)
        .into_iter()
        .filter_map(|reference| location(server, &reference.path, reference.range))
        .collect();
    Ok(Some(json!(locations)))
}

/// The linked references of the page whose URI is the argument, for an editor to show and
/// write back: the page's `title`, the `count` of blocks that name it, and its `blocks`, each
/// with its file's `uri`, its `page` title, the `breadcrumb` of its nearest ancestors, its
/// first line counted from 0 (`start`) and its `lines` with its children's, as the page holds
/// them. A URI outside the garden answers with no blocks.
fn linked_references(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{LINKED_REFERENCES} takes the URI of a page as its argument"
        )));
    };
    let found = server
        .session
        .paths
        .relative_uri(uri)
        .and_then(|path| server.shared.index.linked_references(&path));
    let Some(found) = found else {
        return Ok(Some(json!({"title": "", "count": 0, "blocks": []})));
    };
    let blocks: Vec<Value> = found
        .blocks
        .into_iter()
        .map(|block| {
            json!({
                "uri": server.session.paths.uri(&block.path),
                "page": block.page,
                "breadcrumb": block.breadcrumb,
                "start": block.start,
                "lines": block.lines,
            })
        })
        .collect();
    Ok(Some(json!({
        "title": found.title,
        "count": found.count,
        "blocks": blocks,
    })))
}

/// Every block reference and block embed of the block id given as the argument, in path and
/// then source order, as the block's code lens counts the blocks that hold them.
fn block_references(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let Some(Value::String(id)) = arguments.first() else {
        return Err(invalid(format!(
            "{BLOCK_REFERENCES} takes a block id as its argument"
        )));
    };
    let subject = Subject::Block(id.trim().to_ascii_lowercase());
    let locations: Vec<Location> = server
        .shared
        .index
        .references(&subject, false)
        .into_iter()
        .filter_map(|reference| location(server, &reference.path, reference.range))
        .collect();
    Ok(Some(json!(locations)))
}

/// The day a list command counts from: the `date` of an object argument, written
/// `yyyy-MM-dd`, or today without one.
fn day_argument(command: &str, arguments: &[Value]) -> Answer<JournalDate> {
    let date = match arguments.first() {
        None | Some(Value::Null) => None,
        Some(Value::Object(argument)) => match argument.get("date") {
            None | Some(Value::Null) => None,
            Some(Value::String(day)) => Some(
                logseq_gardener_sdk::journals::DateFormat::parse("yyyy-MM-dd")
                    .expect("a supported pattern")
                    .read(day)
                    .ok_or_else(|| {
                        invalid(format!(
                            "{command} takes a date written yyyy-MM-dd, and got {day}"
                        ))
                    })?,
            ),
            Some(other) => {
                return Err(invalid(format!(
                    "{command} takes a date written yyyy-MM-dd, and got {other}"
                )));
            }
        },
        Some(other) => {
            return Err(invalid(format!(
                "{command} takes an object with a date, and got {other}"
            )));
        }
    };
    Ok(date.unwrap_or_else(clock::today))
}

/// The blocks scheduled or due from a day through the days `:scheduled/future-days` looks
/// ahead, as Logseq lists them under "SCHEDULED AND DEADLINE" on today's journal. The
/// argument is nothing, or an object whose `date` is a `yyyy-MM-dd` day; without a date the
/// day is today. Each item holds the `uri` of the block's file, the `range` of its first line
/// from the bullet, and a `text`: the first line after the bullet, then each planning date as
/// written, two spaces apart.
fn scheduled_deadlines(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let today = day_argument(SCHEDULED_DEADLINES, &arguments)?;
    let server = &*server;
    let items: Vec<Value> = server
        .shared
        .index
        .scheduled_and_deadlines(today)
        .into_iter()
        .filter_map(|block| {
            let place = location(
                server,
                block.path,
                SourceRange::new(block.start, block.line_end),
            )?;
            let text = std::iter::once(block.title)
                .chain(block.dates.iter().copied())
                .collect::<Vec<_>>()
                .join("  ");
            Some(json!({"uri": place.uri, "range": place.range, "text": text}))
        })
        .collect();
    Ok(Some(json!(items)))
}

/// The results of the journal default queries that Logseq shows below the journal of a day,
/// query after query in config order: Logseq's NOW and NEXT for a new graph. The argument is
/// as [`scheduled_deadlines`] takes it. Each block or page a query matches gives an item with
/// the `uri` of its file, a `range`, a block's first line from the bullet or the start of a
/// page's file, and a `text`: the query's title, a colon and a space, then the block's first
/// line after the bullet or the page's title. A value a query finds, such as a count, gives an
/// item with only a `text`, and so does a query `lsg` can't run, whose text says why.
fn now_and_next(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let today = day_argument(NOW_AND_NEXT, &arguments)?;
    let found = server
        .shared
        .index
        .journal_queries(&mut server.shared.queries, today);
    let server = &*server;
    let mut items = Vec::new();
    for query in found {
        match query.outcome {
            Ok(matches) => items.extend(matches.into_iter().filter_map(|item| {
                let text = format!("{}: {}", query.title, item.text);
                // A value a query finds has no file.
                let Some(path) = &item.path else {
                    return Some(json!({ "text": text }));
                };
                let place = location(server, path, item.range)?;
                Some(json!({"uri": place.uri, "range": place.range, "text": text}))
            })),
            Err(reason) => items.push(json!({
                "text": format!("{}: lsg can't run this query yet: {reason}", query.title)
            })),
        }
    }
    Ok(Some(json!(items)))
}

/// A count in the object argument of `command`, or `default` when the object has none.
fn count_argument(command: &str, arguments: &[Value], key: &str, default: usize) -> Answer<usize> {
    match arguments.first().and_then(|argument| argument.get(key)) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Number(number)) => number
            .as_u64()
            .and_then(|count| usize::try_from(count).ok())
            .ok_or_else(|| {
                invalid(format!(
                    "{command} takes a whole number {key}, and got {number}"
                ))
            }),
        Some(other) => Err(invalid(format!(
            "{command} takes a whole number {key}, and got {other}"
        ))),
    }
}

/// The journals of Logseq's Journals view, newest first: today's and then each one before
/// it that has a file or a link. The argument is nothing, or an object with a `date`, as
/// [`scheduled_deadlines`] takes it, a `skip` and a `take`; without them the view starts at
/// today and holds the three journals Logseq shows first.
///
/// The answer's `journals` each hold the journal's `date` written `yyyy-MM-dd`, its `title`,
/// the `uri` of its file or of the file Logseq would create, whether the file `exists`, its
/// `text`, and its `references`: each block of another file that names the journal, once, as
/// Logseq's linked references show it. A reference has the `uri` of its file, the `range` of
/// the first name in the block, the `page` title of that file, the `text` of the block's first
/// line, the `breadcrumb` of its nearest ancestors as `line` and `text`, whether
/// `more_ancestors` come before them, and its `lines` and those of its shown children, each a
/// `line` of the file, a `depth`, whether it starts a block (`bullet`), its `text`, and whether
/// it stands for `more` lines left out. Each journal also holds its `template`: for today's
/// journal with no file or only white space, the `name` and `text` of the default journal
/// template that `lsg.openJournal` writes, and `null` otherwise. `more` says whether older
/// journals follow.
fn recent_journals(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let today = day_argument(RECENT_JOURNALS, &arguments)?;
    let skip = count_argument(RECENT_JOURNALS, &arguments, "skip", 0)?;
    let take = count_argument(
        RECENT_JOURNALS,
        &arguments,
        "take",
        logseq_gardener_sdk::index::FIRST_JOURNALS,
    )?;
    let server = &*server;
    let day_format = logseq_gardener_sdk::journals::DateFormat::parse("yyyy-MM-dd")
        .expect("a supported pattern");
    let found = server.shared.index.recent_journals(today, skip, take);
    let now = clock::now();
    let journals: Vec<Value> = found
        .journals
        .iter()
        .map(|journal| {
            let text = journal.document.map(|document| document.source());
            let template = server
                .shared
                .index
                .new_journal_template(journal.date, today, text, Some(now))
                .map(|template| json!({"name": template.name, "text": template.text}));
            let references: Vec<Value> = journal
                .blocks
                .iter()
                .filter_map(|block| {
                    let document = server.shared.index.document(&block.path)?;
                    let place = location(server, &block.path, block.reference.range)?;
                    let breadcrumb: Vec<Value> = block
                        .breadcrumb
                        .iter()
                        .map(|(line, text)| json!({"line": line, "text": text}))
                        .collect();
                    let lines: Vec<Value> = block
                        .lines
                        .iter()
                        .map(|line| {
                            json!({
                                "line": line.line,
                                "depth": line.depth,
                                "bullet": line.bullet,
                                "text": line.text,
                                "more": line.more,
                            })
                        })
                        .collect();
                    Some(json!({
                        "uri": place.uri,
                        "range": place.range,
                        "page": document.title,
                        "text": block.lines.first().map_or("", |line| line.text.as_str()),
                        "breadcrumb": breadcrumb,
                        "more_ancestors": block.more_ancestors,
                        "lines": lines,
                    }))
                })
                .collect();
            json!({
                "date": day_format.format(journal.date),
                "title": journal.title,
                "uri": server.session.paths.uri(&journal.path),
                "exists": journal.document.is_some(),
                "text": text.unwrap_or(""),
                "references": references,
                "template": template,
            })
        })
        .collect();
    Ok(Some(json!({"journals": journals, "more": found.more})))
}

/// Ask the editor to show a file of the garden and give it the focus. An editor that does
/// not announce `window.showDocument.support` gets no request.
pub(crate) fn show_document(server: &mut Server, path: &Path) -> Answer<()> {
    show_document_at(server, path, None)
}

/// Ask the editor to show the file at `path` with the cursor at `selection`, when the editor
/// shows documents.
pub(crate) fn show_document_at(
    server: &mut Server,
    path: &Path,
    selection: Option<lsp_types::Range>,
) -> Answer<()> {
    let shows = server
        .session
        .client
        .window
        .as_ref()
        .and_then(|window| window.show_document.as_ref())
        .is_some_and(|show| show.support);
    if shows {
        let uri = server.session.paths.uri(path);
        let uri: Uri = uri
            .parse()
            .map_err(|_| failed(format!("{uri} is not a URI")))?;
        server.request::<ShowDocument>(ShowDocumentParams {
            uri,
            external: None,
            take_focus: Some(true),
            selection,
        });
    }
    Ok(())
}

/// Ask the editor to open the file or folder at `path`, relative to the garden root, with the
/// computer's default app, through `window/showDocument` with `external: true`, as Neovim does
/// with `vim.ui.open`. `false` when the editor does not show documents, so gets no request.
pub(crate) fn open_externally(server: &mut Server, path: &Path) -> Answer<bool> {
    let shows = server
        .session
        .client
        .window
        .as_ref()
        .and_then(|window| window.show_document.as_ref())
        .is_some_and(|show| show.support);
    if !shows {
        return Ok(false);
    }
    let uri = server.session.paths.uri(path);
    let uri: Uri = uri
        .parse()
        .map_err(|_| failed(format!("{uri} is not a URI")))?;
    server.request::<ShowDocument>(ShowDocumentParams {
        uri,
        external: Some(true),
        take_focus: None,
        selection: None,
    });
    Ok(true)
}

/// The step in days that `next` and `previous` name, without regard to letter case or outer
/// white space.
fn journal_step(word: &str) -> Option<i64> {
    let word = word.trim();
    if word.eq_ignore_ascii_case("next") {
        Some(1)
    } else if word.eq_ignore_ascii_case("previous") {
        Some(-1)
    } else {
        None
    }
}

/// Show a day's journal in the editor and answer with its file. The argument is `today`,
/// `tomorrow`, `yesterday` or a date in a format Logseq reads; without one it is `today`.
/// `next` and `previous` take the URI of a document as a second argument, and name the day
/// after or before that document's journal, or after or before today when the document is
/// no journal, as Logseq's `g n` and `g p` do.
fn open_journal(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let today = clock::today();
    let date = match arguments.first() {
        None | Some(Value::Null) => today,
        Some(Value::String(day)) if let Some(step) = journal_step(day) => {
            let from = arguments
                .get(1)
                .and_then(Value::as_str)
                .and_then(|uri| server.session.paths.relative_uri(uri))
                .and_then(|path| server.shared.index.journal_date_of(&path))
                .unwrap_or(today);
            JournalDate::from_unix_days(from.unix_days() + step)
        }
        Some(Value::String(day)) => RelativeDay::parse(day)
            .map(|day| day.date(today))
            .or_else(|| parse_journal_reference(day, server.shared.index.journal_formats()))
            .ok_or_else(|| {
                invalid(format!(
                    "{OPEN_JOURNAL} takes today, tomorrow, yesterday, next, previous or a date, \
                     and got {day}"
                ))
            })?,
        Some(other) => {
            return Err(invalid(format!(
                "{OPEN_JOURNAL} takes one string argument, and got {other}"
            )));
        }
    };
    show_journal(server, date).map(Some)
}

/// Show the journal of `date` in the editor, with the journal template written into a new
/// journal of today or a later day, and answer with its file, as `lsg.openJournal` answers.
pub(crate) fn show_journal(server: &mut Server, date: JournalDate) -> Answer<Value> {
    let journal = server.shared.index.journal_destination(date);
    let uri = server.session.paths.uri(&journal.path);
    let template = write_journal_template(server, &journal.path, date)?;
    show_document(server, &journal.path)?;
    Ok(json!({
        "uri": uri,
        "title": server.shared.index.journal_title(date),
        "exists": journal.exists,
        "template": template,
    }))
}

/// Ask the client to write the default journal template into the journal of today or a
/// later day when the journal holds only white space or has no file, as Logseq does when it
/// shows such a journal empty, and answer with the template's name. The client keeps the
/// text in its buffer and writes the file when the person saves it.
fn write_journal_template(
    server: &mut Server,
    path: &Path,
    date: JournalDate,
) -> Answer<Option<String>> {
    let open = open_buffer(server, path);
    let text = match &open {
        Some((open_uri, _)) => server.session.buffers.get(open_uri).cloned(),
        None => fs::read_to_string(server.session.paths.root().join(path)).ok(),
    };
    let Some(template) = server.shared.index.new_journal_template(
        date,
        clock::today(),
        text.as_deref(),
        Some(clock::now()),
    ) else {
        return Ok(None);
    };
    let uri = match &open {
        Some((open_uri, _)) => open_uri.clone(),
        None => server.session.paths.uri(path),
    };
    let uri: Uri = uri
        .parse()
        .map_err(|_| failed(format!("{uri} is not a URI")))?;
    let text = text.unwrap_or_default();
    let lines = LineIndex::new(&text);
    let end = server.session.encoding.position(&text, &lines, text.len());
    let mut operations = Vec::new();
    if open.is_none() && !server.session.paths.root().join(path).exists() {
        operations.push(DocumentChangeOperation::Op(ResourceOp::Create(
            CreateFile {
                uri: uri.clone(),
                options: Some(CreateFileOptions {
                    overwrite: Some(false),
                    ignore_if_exists: Some(true),
                }),
                annotation_id: None,
            },
        )));
    }
    operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
            uri,
            version: open.map(|(_, version)| version),
        },
        edits: vec![OneOf::Left(TextEdit {
            range: Range::new(Position::new(0, 0), end),
            new_text: template.text,
        })],
    }));
    server.apply_edit(ApplyWorkspaceEditParams {
        label: Some(format!("Write the template {}", template.name)),
        edit: WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(operations)),
            ..WorkspaceEdit::default()
        },
    })?;
    Ok(Some(template.name))
}

/// Show a page in the editor by its name and answer with its file. A title or an alias leads
/// to the page's file, and any other name to the file Logseq would create for it, which the
/// server does not write.
///
/// In a garden that sets `:lsg/url-safe-page-names true`, a name that leads to no file and
/// is not URL-safe shows nothing: the answer holds `unsafe` and `suggestion`, the suggested
/// name or null, so the client can ask which name to use. A second argument
/// `{"keepName": true}` opens the typed name anyway.
fn open_page(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let keep_name = arguments
        .get(1)
        .and_then(|options| options.get("keepName"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let name = match arguments.first() {
        Some(Value::String(name)) if !name.trim().is_empty() => name.trim().to_owned(),
        other => {
            return Err(invalid(format!(
                "{OPEN_PAGE} takes a page name, and got {}",
                other.map_or_else(|| "nothing".to_owned(), Value::to_string)
            )));
        }
    };
    let destination = server
        .shared
        .index
        .destinations(&Target::Page(name.clone()))
        .into_iter()
        .next()
        .ok_or_else(|| invalid(format!("{OPEN_PAGE} cannot make a file name from {name}")))?;
    let title = server
        .shared
        .index
        .document(&destination.path)
        .and_then(|document| document.title.clone())
        .unwrap_or_else(|| name.clone());
    let uri = server.session.paths.uri(&destination.path);
    if !destination.exists
        && !keep_name
        && server.shared.index.settings().url_safe_page_names
        && !unsafe_parts(&name).is_empty()
    {
        return Ok(Some(json!({
            "uri": uri,
            "title": title,
            "exists": false,
            "unsafe": true,
            "suggestion": url_safe_name(&name),
        })));
    }
    show_document(server, &destination.path)?;
    Ok(Some(json!({
        "uri": uri,
        "title": title,
        "exists": destination.exists,
    })))
}

/// Answer with the pages `:default-home` in `logseq/config.edn` names: the `page` Logseq's
/// `g h` opens, or `null` for the Journals view, and the `sidebar` pages Logseq opens in its
/// right sidebar when the graph loads, in config order. Each page is its `name`, its file's
/// `uri` and whether the file `exists`. As in Logseq 0.10.15, a `:page` that names no page
/// Logseq knows falls back to the Journals view, a sidebar name Logseq knows no page for is
/// left out, and `Contents` is always known
/// ([`get-default-home-if-valid` and `main-content`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/container.cljs#L277-L286)).
/// `journals` is `false` when `:feature/enable-journals? false` turns the Journals view off.
/// Opens nothing; the client opens the files.
fn home(server: &Server) -> Value {
    let settings = server.shared.index.settings();
    let page = |name: &str| {
        if !server.shared.index.knows_page(name) {
            return None;
        }
        let destination = server
            .shared
            .index
            .destinations(&Target::Page(name.to_owned()))
            .into_iter()
            .next()?;
        let title = server
            .shared
            .index
            .document(&destination.path)
            .and_then(|document| document.title.clone())
            .unwrap_or_else(|| name.trim().to_owned());
        Some(json!({
            "name": title,
            "uri": server.session.paths.uri(&destination.path),
            "exists": destination.exists,
        }))
    };
    let sidebar: Vec<Value> = settings
        .sidebar
        .iter()
        .filter(|name| !name.trim().is_empty())
        .filter_map(|name| page(name))
        .collect();
    json!({
        "page": settings.home_page.as_deref().and_then(page),
        "sidebar": sidebar,
        "journals": settings.features.journals,
    })
}

/// The argument of `lsg.assetLink`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssetLink {
    text_document: TextDocumentIdentifier,
    file_name: Value,
}

/// Answer with the file in `assets/` that Logseq would write for a file pasted into a
/// document, as its `path` from the garden root and its `uri`, and with the `link` Logseq
/// would insert in that document. Writes nothing; the client saves the file.
fn asset_link(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: AssetLink = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{ASSET_LINK} takes one argument with textDocument and fileName"
            ))
        })?;
    let file_name = match &argument.file_name {
        Value::String(name) if !name.trim().is_empty() => name.as_str(),
        _ => {
            return Err(invalid(format!(
                "{ASSET_LINK} takes a fileName that is a non-empty string"
            )));
        }
    };
    let uri = argument.text_document.uri.as_str();
    let document = server
        .session
        .paths
        .relative_uri(uri)
        .ok_or_else(|| failed(format!("{uri} is not a file of the garden")))?;
    let name = pasted_file_name(file_name, clock::unix_millis(), 0);
    let path = Path::new("assets").join(name);
    Ok(Some(json!({
        "path": path.to_string_lossy().replace('\\', "/"),
        "uri": server.session.paths.uri(&path),
        "link": pasted_link(file_name, &document, &path),
    })))
}

/// The argument of `lsg.addAsset`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AddAsset {
    text_document: TextDocumentIdentifier,
    source: Value,
}

/// Copy the file at `source` into the garden's `assets/` folder under the name Logseq gives a
/// file it uploads, and answer with its `path`, `uri` and `link`, as `lsg.assetLink` answers.
/// Refuses, copying nothing, when the source is not an absolute path to a readable regular
/// file or a file already has the copy's name, and leaves no partial copy.
fn add_asset(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: AddAsset = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{ADD_ASSET} takes one argument with textDocument and source"
            ))
        })?;
    let source = match &argument.source {
        Value::String(source) if Path::new(source).is_absolute() => PathBuf::from(source),
        _ => {
            return Err(invalid(format!(
                "{ADD_ASSET} takes a source that is an absolute path"
            )));
        }
    };
    let uri = argument.text_document.uri.as_str();
    let document = server
        .session
        .paths
        .relative_uri(uri)
        .ok_or_else(|| failed(format!("{uri} is not a file of the garden")))?;
    if !fs::metadata(&source).is_ok_and(|metadata| metadata.is_file()) {
        return Err(failed(format!("{} is not a file", source.display())));
    }
    let file_name = source
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| failed(format!("{} has no file name", source.display())))?;
    let path = fs::File::open(&source)
        .and_then(|mut from| {
            copy_to_assets(
                &mut from,
                server.session.paths.root(),
                &file_name,
                clock::unix_millis(),
            )
        })
        .map_err(|error| {
            failed(format!(
                "could not copy {} to assets/: {error}",
                source.display()
            ))
        })?;
    Ok(Some(json!({
        "path": path.to_string_lossy().replace('\\', "/"),
        "uri": server.session.paths.uri(&path),
        "link": pasted_link(&file_name, &document, &path),
    })))
}

/// The most names `copy_to_assets` tries before it gives up, so a folder it cannot write to
/// does not keep it trying forever.
const ASSET_NAME_TRIES: usize = 1_000;

/// Copy what `from` reads into `assets/` under `root`, named `file_name` as Logseq names an
/// upload at `millis`, and answer with the copy's path from `root`. The name ends in `_0`
/// unless a file already has it, as when the same file is added twice in one millisecond;
/// then the count rises to the first free name. Logseq 0.10.15 writes over a file with the
/// same name, and `lsg` keeps the earlier file instead. Each name is created only if it is
/// free, so two copies at once never write the same file. `lsg.addAsset` reads a file on
/// disk, and the live view reads the bytes a browser sends.
pub(crate) fn copy_to_assets(
    from: &mut dyn std::io::Read,
    root: &Path,
    file_name: &str,
    millis: u128,
) -> std::io::Result<PathBuf> {
    let folder = root.join("assets");
    fs::create_dir_all(&folder)?;
    let mut taken = None;
    for index in 0..ASSET_NAME_TRIES {
        let path = Path::new("assets").join(pasted_file_name(file_name, millis, index));
        match copy_new(from, &root.join(&path)) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                taken = Some(error);
            }
            Err(error) => return Err(error),
        }
    }
    Err(taken.expect("at least one name was tried"))
}

/// Copy what `from` reads to `target`, a file that must not exist yet. Removes the partial
/// file when the copy fails.
fn copy_new(from: &mut dyn std::io::Read, target: &Path) -> std::io::Result<()> {
    let mut to = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    std::io::copy(from, &mut to)
        .and_then(|_| to.sync_all())
        .inspect_err(|_| {
            let _ = fs::remove_file(target);
        })
}

/// The argument of `lsg.pageNames`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageNames {
    typed: String,
    text_document: Option<TextDocumentIdentifier>,
}

/// Answer with the page names that complete a typed name, as completion after `[[` offers
/// them, and with the namespace of a page's title when the argument names a document.
fn page_names(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: PageNames = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| invalid(format!("{PAGE_NAMES} takes one argument with typed")))?;
    let context = CompletionContext {
        kind: CompletionKind::PageLink,
        replace: SourceRange::new(0, argument.typed.len()),
        typed: argument.typed,
        needs_space: false,
    };
    let open = server.open_paths();
    let names: Vec<String> = server
        .shared
        .index
        .completions_for(
            &open,
            None,
            Some(clock::now()),
            None,
            &context,
            completion::LIMIT,
        )
        .candidates
        .into_iter()
        .map(|candidate| candidate.label)
        .collect();
    let mut answer = json!({ "names": names });
    if let Some(document) = argument.text_document {
        let uri = document.uri.as_str();
        let title = server
            .session
            .paths
            .relative_uri(uri)
            .and_then(|path| server.shared.index.document(&path))
            .and_then(|document| document.title.clone())
            .ok_or_else(|| failed(format!("{uri} is not a page of the garden")))?;
        answer["namespace"] = json!(namespace_of(&title));
    }
    Ok(Some(answer))
}

/// The part of a page title up to and including its last `/`, or an empty string for a
/// title outside any namespace.
fn namespace_of(title: &str) -> &str {
    title.rfind('/').map_or("", |slash| &title[..=slash])
}

/// The argument of `lsg.blockReference`: a text document with a position or a range.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BlockReferenceArgument {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
}

/// Answer with the reference to the block that holds a position, as Logseq's "Copy block
/// ref" gives it, and write the block's `id::` line when it has none. With a range in place
/// of the position, answer with the references to every block that has a line of its own
/// in the range, as Logseq's "Copy block refs" and "Copy block embeds" give them for a
/// selection, and write each missing `id::` line in one edit.
fn block_reference(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{BLOCK_REFERENCE} takes one argument with textDocument and position or range"
        ))
    };
    let argument: BlockReferenceArgument = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let refused = |server: &mut Server, refusal: &dyn std::fmt::Display| {
        let message = format!("lsg lsp has no block reference to copy: {refusal}.");
        server.show(MessageType::WARNING, &message);
        failed(message)
    };
    let range = match (argument.range, argument.position) {
        (Some(range), _) => range,
        (None, Some(position)) => {
            let offset = server.session.encoding.document_offset(document, position);
            let found = match server.shared.index.block_reference_at(&path, offset) {
                Ok(found) => found,
                Err(refusal) => return Err(refused(server, &refusal)),
            };
            if let Some(write) = &found.write {
                let text = document.source().to_owned();
                let (uri, version) = match open_buffer(server, &path) {
                    Some((uri, version)) => (uri, Some(version)),
                    None => (server.session.paths.uri(&path), None),
                };
                send_id_line(server, &uri, version, &text, write.insert_at, &write.text)?;
            }
            return Ok(Some(json!({
                "id": found.id,
                "reference": found.reference(),
                "embed": found.embed(),
                "wroteId": found.write.is_some(),
            })));
        }
        (None, None) => return Err(takes()),
    };
    let (start, end) = (
        server
            .session
            .encoding
            .document_offset(document, range.start),
        server.session.encoding.document_offset(document, range.end),
    );
    let range = SourceRange::new(start.min(end), start.max(end));
    let found = match server.shared.index.block_references_in(&path, range) {
        Ok(found) => found,
        Err(refusal) => return Err(refused(server, &refusal)),
    };
    let writes: Vec<Replacement> = found
        .writes()
        .map(|write| Replacement {
            range: SourceRange::new(write.insert_at, write.insert_at),
            text: write.text.clone(),
        })
        .collect();
    if !writes.is_empty() {
        let label = match writes.len() {
            1 => "Write the block id".to_owned(),
            ids => format!("Write {ids} block ids"),
        };
        send_replacements(server, &path, &writes.iter().collect::<Vec<_>>(), &label)?;
    }
    Ok(Some(json!({
        "ids": found.blocks.iter().map(|(reference, _)| &reference.id).collect::<Vec<_>>(),
        "reference": found.references(),
        "embed": found.embeds(),
        "wroteIds": writes.len(),
    })))
}

/// The argument of `lsg.cycleTask`, `lsg.toggleTaskDone` and `lsg.switchTask`: a text
/// document with a
/// position or a range.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CycleTask {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
}

/// Move the block that holds a position to its next task state, as Logseq's "Toggle TODO"
/// does, and answer with the marker the block had and the one it has now. With a range in
/// place of the position, move every block that has a line of its own in the range, in one
/// edit, and answer with one step for each block that changed. For `command`
/// `lsg.toggleTaskDone`, check or uncheck the task in place of the next task state, as a
/// click on Logseq's checkbox does. For `lsg.switchTask`, swap `TODO` and `DOING`, or
/// `LATER` and `NOW`, as a click on Logseq's marker switch does.
fn cycle_task(server: &mut Server, arguments: Vec<Value>, command: &str) -> Answer<Option<Value>> {
    let checkbox = command == TOGGLE_TASK_DONE;
    let switch = command == SWITCH_TASK;
    let takes = || {
        invalid(format!(
            "{command} takes one argument with textDocument and position or range"
        ))
    };
    let argument: CycleTask = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = |position| server.session.encoding.document_offset(document, position);
    let now = clock::now();
    let planned = match (argument.range, argument.position) {
        (Some(range), _) => {
            let (start, end) = (offset(range.start), offset(range.end));
            let range = SourceRange::new(start.min(end), start.max(end));
            let planned = if checkbox {
                server.shared.index.toggle_tasks_done(&path, range, now)
            } else if switch {
                server.shared.index.switch_tasks(&path, range, now)
            } else {
                server.shared.index.next_task_states(&path, range, now)
            };
            planned.map(|planned| {
                let title = if checkbox || switch {
                    planned.checkbox_title()
                } else {
                    planned.title()
                };
                let answer = json!({
                    "steps": planned.steps.iter().map(step_answer).collect::<Vec<_>>(),
                    "title": title,
                });
                (title, planned.steps, answer)
            })
        }
        (None, Some(position)) => {
            let offset = offset(position);
            if checkbox {
                server.shared.index.toggle_task_done(&path, offset, now)
            } else if switch {
                server.shared.index.switch_task(&path, offset, now)
            } else {
                server.shared.index.next_task_state(&path, offset, now)
            }
            .map(|step| (step.title(), vec![step.clone()], step_answer(&step)))
        }
        (None, None) => return Err(takes()),
    };
    let (title, steps, answer) = match planned {
        Ok(planned) => planned,
        Err(refusal) => {
            let message = format!("lsg lsp changed no task marker: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    let replacements: Vec<&Replacement> = steps.iter().flat_map(|step| &step.edits).collect();
    send_replacements(server, &path, &replacements, &title)?;
    Ok(Some(answer))
}

/// Ask the client to apply replacements to a document of the garden in one step, with the
/// buffer's version when the client has the document open.
pub(crate) fn send_replacements(
    server: &mut Server,
    path: &Path,
    replacements: &[&Replacement],
    label: &str,
) -> Answer<()> {
    let uri = server.session.paths.uri(path);
    let Some(document) = server.shared.index.document(path) else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let edits = replacements
        .iter()
        .map(|replacement| TextEdit {
            range: server.session.encoding.range(document, replacement.range),
            new_text: replacement.text.clone(),
        })
        .collect();
    let (uri, version) = match open_buffer(server, path) {
        Some((uri, version)) => (uri, Some(version)),
        None => (uri, None),
    };
    send_edits(server, &uri, version, edits, label)
}

/// The argument of `lsg.resizeImage`: a text document, a position, and a width and height in
/// pixels, or neither to take the size away.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResizeImage {
    text_document: TextDocumentIdentifier,
    position: Position,
    width: Option<u32>,
    height: Option<u32>,
}

/// Write the size after the image link at a position, as a drag on the image's edge does in
/// Logseq, or take the size away when the argument has no width and height. Answer with the
/// size written, or `null` when it took the size away.
fn resize_image(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{RESIZE_IMAGE} takes one argument with textDocument, position, and a width and height or neither"
        ))
    };
    let argument: ResizeImage = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let size = match (argument.width, argument.height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => Some(ImageSize { width, height }),
        (None, None) => None,
        _ => return Err(takes()),
    };
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = server
        .session
        .encoding
        .document_offset(document, argument.position);
    let planned = match server.shared.index.resize_image(&path, offset, size) {
        Ok(planned) => planned,
        Err(refusal) => {
            let message = format!("lsg lsp resized no image: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    send_replacements(server, &path, &[&planned.edit], &planned.title())?;
    Ok(Some(match planned.size {
        Some(size) => json!({"width": size.width, "height": size.height}),
        None => Value::Null,
    }))
}

/// The argument of `lsg.setPriority`: a text document with a position or a range, and the
/// priority.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetPriority {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
    priority: String,
}

/// Write a priority into the block that holds a position, as Logseq's `/A`, `/B` and `/C`
/// commands do, and answer with the priority the block had and the one it has now. With a
/// range in place of the position, write it into every block that has a line of its own in
/// the range, in one edit, and answer with one step for each block that changed.
fn set_priority(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{SET_PRIORITY} takes one argument with textDocument, position or range, and priority A, B or C"
        ))
    };
    let argument: SetPriority = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let priority = Priority::from_letter(&argument.priority).ok_or_else(takes)?;
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = |position| server.session.encoding.document_offset(document, position);
    let planned = match (argument.range, argument.position) {
        (Some(range), _) => {
            let (start, end) = (offset(range.start), offset(range.end));
            let range = SourceRange::new(start.min(end), start.max(end));
            server
                .shared
                .index
                .set_priorities(&path, range, priority)
                .map(|planned| {
                    let title = planned.title();
                    let answer = json!({
                        "steps": planned.steps.iter().map(priority_answer).collect::<Vec<_>>(),
                        "title": title,
                    });
                    (title, planned.steps, answer)
                })
        }
        (None, Some(position)) => server
            .shared
            .index
            .set_priority(&path, offset(position), priority)
            .map(|step| (step.title(), vec![step.clone()], priority_answer(&step))),
        (None, None) => return Err(takes()),
    };
    let (title, steps, answer) = match planned {
        Ok(planned) => planned,
        Err(refusal) => {
            let message = format!("lsg lsp set no priority: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    let replacements: Vec<&Replacement> = steps.iter().map(|step| &step.edit).collect();
    send_replacements(server, &path, &replacements, &title)?;
    Ok(Some(answer))
}

/// The argument of `lsg.setHeading`: a text document with a position or a range, and the
/// heading: `1` to `6`, `auto`, or `none`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetHeading {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
    heading: String,
}

/// Set the heading of the block that holds a position, as Logseq's heading menu does: `1`
/// to `6` write `#` marks, `auto` writes `heading:: true`, and `none` takes the heading
/// away. With a range in place of the position, set it on every block that has a line of
/// its own in the range, in one edit, and answer with one step for each block that changed.
fn set_heading(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{SET_HEADING} takes one argument with textDocument, position or range, and heading 1 to 6, auto or none"
        ))
    };
    let argument: SetHeading = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let to = match argument.heading.to_ascii_lowercase().as_str() {
        "none" => None,
        word => Some(Heading::from_word(word).ok_or_else(takes)?),
    };
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = |position| server.session.encoding.document_offset(document, position);
    let planned = match (argument.range, argument.position) {
        (Some(range), _) => {
            let (start, end) = (offset(range.start), offset(range.end));
            let range = SourceRange::new(start.min(end), start.max(end));
            server
                .shared
                .index
                .set_headings(&path, range, to)
                .map(|planned| {
                    let title = planned.title();
                    let answer = json!({
                        "steps": planned.steps.iter().map(heading_answer).collect::<Vec<_>>(),
                        "title": title,
                    });
                    (title, planned.steps, answer)
                })
        }
        (None, Some(position)) => server
            .shared
            .index
            .set_heading(&path, offset(position), to)
            .map(|step| (step.title(), vec![step.clone()], heading_answer(&step))),
        (None, None) => return Err(takes()),
    };
    let (title, steps, answer) = match planned {
        Ok(planned) => planned,
        Err(refusal) => {
            let message = format!("lsg lsp set no heading: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    let replacements: Vec<&Replacement> = steps.iter().flat_map(|step| &step.edits).collect();
    send_replacements(server, &path, &replacements, &title)?;
    Ok(Some(answer))
}

/// The argument of `lsg.toggleNumberList`: a text document with a position or a range.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ToggleNumberList {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
}

/// Turn a numbered list on or off for the block that holds a position, or for every block
/// that has a line of its own in a range, in one edit, as Logseq's `t n` does: when any of
/// the blocks has `logseq.order-list-type:: number`, remove the property from each,
/// and otherwise write it on each.
fn toggle_number_list(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{TOGGLE_NUMBER_LIST} takes one argument with textDocument and position or range"
        ))
    };
    let argument: ToggleNumberList = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let offset = |position| server.session.encoding.document_offset(document, position);
    let range = match (argument.range, argument.position) {
        (Some(range), _) => {
            let (start, end) = (offset(range.start), offset(range.end));
            SourceRange::new(start.min(end), start.max(end))
        }
        (None, Some(position)) => {
            let at = offset(position);
            SourceRange::new(at, at)
        }
        (None, None) => return Err(takes()),
    };
    let steps = match server.shared.index.toggle_number_list(&path, range) {
        Ok(steps) => steps,
        Err(refusal) => {
            let message = format!("lsg lsp changed no number list: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    let title = steps.title();
    let replacements: Vec<&Replacement> = steps.edits.iter().collect();
    send_replacements(server, &path, &replacements, &title)?;
    Ok(Some(json!({
        "numbered": steps.numbered,
        "blocks": steps.blocks,
        "title": title,
    })))
}

/// A heading as `lsg.setHeading` answers it: `1` to `6`, `auto`, or `none`.
fn heading_word(heading: Option<Heading>) -> String {
    match heading {
        Some(Heading::Level(level)) => level.to_string(),
        Some(Heading::Auto) => "auto".to_owned(),
        None => "none".to_owned(),
    }
}

/// One step as `lsg.setHeading` answers it.
fn heading_answer(step: &HeadingStep) -> Value {
    json!({
        "from": heading_word(step.from),
        "to": heading_word(step.to),
        "title": step.title(),
    })
}

/// One step as `lsg.setPriority` answers it.
fn priority_answer(step: &PriorityStep) -> Value {
    json!({
        "from": step.from.map(Priority::letter),
        "to": step.to.letter(),
        "title": step.title(),
    })
}

/// One step as `lsg.cycleTask`, `lsg.toggleTaskDone` and `lsg.switchTask` answer it.
fn step_answer(step: &TaskStep) -> Value {
    json!({
        "from": step.from,
        "to": step.to,
        "title": step.title(),
    })
}

/// The argument of `lsg.moveBlocks`: a text document with a position or a range, and the
/// name of the page that receives the blocks.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MoveBlocks {
    text_document: TextDocumentIdentifier,
    position: Option<Position>,
    range: Option<Range>,
    page: String,
}

/// Move the block at a position, or the blocks of a range, with their children, to the end
/// of the page a name leads to, as dragging a bullet onto another page does in Logseq. One
/// edit creates the receiving file when it has none and changes both documents.
fn move_blocks(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{MOVE_BLOCKS} takes one argument with textDocument, position or range, and page"
        ))
    };
    let argument: MoveBlocks = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let uri = argument.text_document.uri.as_str();
    let (Some(path), Some(document)) =
        (server.session.paths.relative_uri(uri), server.document(uri))
    else {
        return Err(failed(format!("{uri} is not a page of the garden")));
    };
    let range = match (argument.range, argument.position) {
        (Some(range), _) => {
            let (start, end) = (
                server
                    .session
                    .encoding
                    .document_offset(document, range.start),
                server.session.encoding.document_offset(document, range.end),
            );
            SourceRange::new(start.min(end), start.max(end))
        }
        (None, Some(position)) => {
            let offset = server.session.encoding.document_offset(document, position);
            SourceRange::new(offset, offset)
        }
        (None, None) => return Err(takes()),
    };
    let moved = match server
        .shared
        .index
        .move_blocks(&path, range, &argument.page)
    {
        Ok(moved) => moved,
        Err(refusal) => {
            let message = format!("lsg lsp moved no block: {refusal}.");
            server.show(MessageType::WARNING, &message);
            return Err(failed(message));
        }
    };
    // A file on disk that the index has not read, such as a hidden page, would take the blocks
    // at its start, before its properties.
    if moved.append.is_none() && server.session.paths.root().join(&moved.path).exists() {
        let message = format!(
            "lsg lsp moved no block: {} exists, but lsg lsp has not read it.",
            moved.path.display()
        );
        server.show(MessageType::WARNING, &message);
        return Err(failed(message));
    }
    let title = moved.title();
    let page_uri = server.session.paths.uri(&moved.path);
    let parse = |uri: String| -> Answer<Uri> {
        uri.parse()
            .map_err(|_| failed(format!("{uri} is not a URI")))
    };
    let mut operations = Vec::new();
    match &moved.append {
        Some(append) => {
            let page_document = server
                .shared
                .index
                .document(&moved.path)
                .ok_or_else(|| failed(format!("{page_uri} is not a page of the garden")))?;
            let edit = TextEdit {
                range: server.session.encoding.range(page_document, append.range),
                new_text: append.text.clone(),
            };
            let (uri, version) = match open_buffer(server, &moved.path) {
                Some((uri, version)) => (uri, Some(version)),
                None => (page_uri.clone(), None),
            };
            operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier {
                    uri: parse(uri)?,
                    version,
                },
                edits: vec![OneOf::Left(edit)],
            }));
        }
        None => {
            let uri = parse(page_uri.clone())?;
            operations.push(DocumentChangeOperation::Op(ResourceOp::Create(
                CreateFile {
                    uri: uri.clone(),
                    options: Some(CreateFileOptions {
                        overwrite: Some(false),
                        ignore_if_exists: Some(true),
                    }),
                    annotation_id: None,
                },
            )));
            operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
                text_document: OptionalVersionedTextDocumentIdentifier { uri, version: None },
                edits: vec![OneOf::Left(TextEdit {
                    range: Range::new(Position::new(0, 0), Position::new(0, 0)),
                    new_text: moved.new_file_text(),
                })],
            }));
        }
    }
    let document = server
        .shared
        .index
        .document(&path)
        .ok_or_else(|| failed(format!("{uri} is not a page of the garden")))?;
    let edits = moved
        .edits
        .iter()
        .map(|edit| {
            OneOf::Left(TextEdit {
                range: server.session.encoding.range(document, edit.range),
                new_text: edit.text.clone(),
            })
        })
        .collect();
    let (source_uri, version) = match open_buffer(server, &path) {
        Some((uri, version)) => (uri, Some(version)),
        None => (server.session.paths.uri(&path), None),
    };
    operations.push(DocumentChangeOperation::Edit(TextDocumentEdit {
        text_document: OptionalVersionedTextDocumentIdentifier {
            uri: parse(source_uri)?,
            version,
        },
        edits,
    }));
    server.apply_edit(ApplyWorkspaceEditParams {
        label: Some(title.clone()),
        edit: WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(operations)),
            ..WorkspaceEdit::default()
        },
    })?;
    Ok(Some(json!({
        "name": moved.name,
        "uri": page_uri,
        "created": moved.append.is_none(),
        "blocks": moved.blocks,
        "title": title,
    })))
}

/// The URI and version of the buffer the client has open for a file of the garden.
pub(crate) fn open_buffer(server: &Server, path: &Path) -> Option<(String, i32)> {
    server
        .session
        .versions
        .iter()
        .find_map(|(open_uri, version)| {
            (server.session.paths.relative_uri(open_uri).as_deref() == Some(path))
                .then(|| (open_uri.clone(), *version))
        })
}

/// Write only the `id::` line of the block that starts at `block_start` of `path`, as
/// `lsg.writeBlockId` does without a reference: to the open buffer when one has the file, and
/// otherwise to the file's text.
pub(crate) fn write_id_line(
    server: &mut Server,
    path: PathBuf,
    block_start: usize,
    first_line: String,
    id: String,
) -> Answer<()> {
    let argument = WriteBlockId {
        path,
        block_start,
        first_line,
        id,
        reference: None,
    };
    let argument = serde_json::to_value(argument).map_err(|error| failed(error.to_string()))?;
    write_block_id(server, vec![argument]).map(|_| ())
}

fn write_block_id(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: WriteBlockId = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| invalid(format!("{WRITE_BLOCK_ID} takes one object argument")))?;
    let uri = server.session.paths.uri(&argument.path);
    // The open buffer's text and version, or the indexed file.
    let open = open_buffer(server, &argument.path);
    let (uri, version, text) = match &open {
        Some((open_uri, version)) => match server.session.buffers.get(open_uri) {
            Some(text) => (open_uri.clone(), Some(*version), text.clone()),
            None => return Err(failed("the block's buffer has no text")),
        },
        None => match server.shared.index.document(&argument.path) {
            Some(document) => (uri, None, document.source().to_owned()),
            None => {
                return Err(refuse(
                    server,
                    &argument,
                    "the file is not in the garden".to_owned(),
                ));
            }
        },
    };
    let (at, line) = match id_line_edit(
        &text,
        argument.block_start,
        &argument.first_line,
        &argument.id,
    ) {
        Ok(edit) => edit,
        Err(refusal) => return Err(refuse(server, &argument, refusal.to_string())),
    };
    let Some(reference) = &argument.reference else {
        send_id_line(server, &uri, version, &text, at, &line)?;
        return Ok(None);
    };
    // Both sides are checked before anything is sent, and the id line and the reference go
    // in one workspace edit, so a client that applies a workspace edit whole writes both or
    // neither.
    let same = server.session.paths.relative_uri(&reference.uri).as_deref()
        == Some(argument.path.as_path());
    let (reference_version, reference_text) = if same {
        (version, text.clone())
    } else {
        match server.session.buffers.get(&reference.uri) {
            Some(text) => (
                server.session.versions.get(&reference.uri).copied(),
                text.clone(),
            ),
            None => {
                return Err(refuse(
                    server,
                    &argument,
                    "the buffer being completed is not open".to_owned(),
                ));
            }
        }
    };
    let Some(replaced) = typed_reference_range(&reference_text, reference) else {
        return Err(refuse(
            server,
            &argument,
            "the typed text after (( has changed".to_owned(),
        ));
    };
    let reference_lines = LineIndex::new(&reference_text);
    let range = Range::new(
        server
            .session
            .encoding
            .position(&reference_text, &reference_lines, replaced.start),
        server
            .session
            .encoding
            .position(&reference_text, &reference_lines, replaced.end),
    );
    let reference_edit = TextEdit {
        range,
        new_text: format!("{}))", argument.id),
    };
    if same {
        let lines = LineIndex::new(&text);
        let position = server.session.encoding.position(&text, &lines, at);
        let id_edit = TextEdit {
            range: Range::new(position, position),
            new_text: line,
        };
        send_edits(
            server,
            &uri,
            version,
            vec![id_edit, reference_edit],
            "Reference the block",
        )?;
    } else {
        let lines = LineIndex::new(&text);
        let position = server.session.encoding.position(&text, &lines, at);
        let id_edit = TextEdit {
            range: Range::new(position, position),
            new_text: line,
        };
        edits_request(
            server,
            vec![
                (uri, version, vec![id_edit]),
                (
                    reference.uri.clone(),
                    reference_version,
                    vec![reference_edit],
                ),
            ],
            "Reference the block",
        )?;
    }
    Ok(None)
}

/// The text a reference replaces: the typed text after `((` and the text after the cursor
/// that completion replaced, such as the rest of the name and `))`. `None` when the text no
/// longer holds `((` and both there.
fn typed_reference_range(text: &str, reference: &TypedReference) -> Option<std::ops::Range<usize>> {
    let start = reference.start;
    if !text.get(..start)?.ends_with("((") {
        return None;
    }
    let replaced = format!("{}{}", reference.typed, reference.tail);
    text.get(start..)?
        .starts_with(&replaced)
        .then(|| start..start + replaced.len())
}

/// Ask the client to insert an `id::` line at an offset of a document's text. The edit
/// carries the buffer's version when the client has the document open.
fn send_id_line(
    server: &mut Server,
    uri: &str,
    version: Option<i32>,
    text: &str,
    at: usize,
    line: &str,
) -> Answer<()> {
    let lines = LineIndex::new(text);
    let position = server.session.encoding.position(text, &lines, at);
    send_edit(
        server,
        uri,
        version,
        Range::new(position, position),
        line,
        "Write the block id",
    )
}

/// Ask the client to replace a range of a document. The edit carries the buffer's version
/// when the client has the document open.
fn send_edit(
    server: &mut Server,
    uri: &str,
    version: Option<i32>,
    range: Range,
    new_text: &str,
    label: &str,
) -> Answer<()> {
    let edit = TextEdit {
        range,
        new_text: new_text.to_owned(),
    };
    send_edits(server, uri, version, vec![edit], label)
}

/// Ask the client to apply edits to one document in one step. The edits carry the buffer's
/// version when the client has the document open.
pub(crate) fn send_edits(
    server: &mut Server,
    uri: &str,
    version: Option<i32>,
    edits: Vec<TextEdit>,
    label: &str,
) -> Answer<()> {
    edit_request(server, uri, version, edits, label).map(|_| ())
}

/// Ask the client to apply `edits` to the document at `uri`, as [`send_edits`] does, and
/// answer with the request's id, so the caller can match the client's answer.
pub(crate) fn edit_request(
    server: &mut Server,
    uri: &str,
    version: Option<i32>,
    edits: Vec<TextEdit>,
    label: &str,
) -> Answer<lsp_server::RequestId> {
    edits_request(server, vec![(uri.to_owned(), version, edits)], label)
}

/// Ask the client to apply edits to several documents in one workspace edit, each document
/// with its URI, its buffer's version when it is open, and its edits.
fn edits_request(
    server: &mut Server,
    documents: Vec<(String, Option<i32>, Vec<TextEdit>)>,
    label: &str,
) -> Answer<lsp_server::RequestId> {
    let mut parsed = Vec::with_capacity(documents.len());
    for (uri, version, edits) in documents {
        let uri: Uri = uri
            .parse()
            .map_err(|_| failed(format!("{uri} is not a URI")))?;
        parsed.push((uri, version, edits));
    }
    let supports_versions = server
        .session
        .client
        .workspace
        .as_ref()
        .and_then(|workspace| workspace.workspace_edit.as_ref())
        .and_then(|edit| edit.document_changes)
        == Some(true);
    let any_version = parsed.iter().any(|(_, version, _)| version.is_some());
    let workspace_edit = if supports_versions || any_version {
        WorkspaceEdit {
            document_changes: Some(DocumentChanges::Operations(
                parsed
                    .into_iter()
                    .map(|(uri, version, edits)| {
                        DocumentChangeOperation::Edit(TextDocumentEdit {
                            text_document: OptionalVersionedTextDocumentIdentifier { uri, version },
                            edits: edits.into_iter().map(OneOf::Left).collect(),
                        })
                    })
                    .collect(),
            )),
            ..WorkspaceEdit::default()
        }
    } else {
        WorkspaceEdit {
            changes: Some(
                parsed
                    .into_iter()
                    .map(|(uri, _, edits)| (uri, edits))
                    .collect(),
            ),
            ..WorkspaceEdit::default()
        }
    };
    server.apply_edit(ApplyWorkspaceEditParams {
        // An empty label asks for no message: Neovim prints the label of each edit.
        label: (!label.is_empty()).then(|| label.to_owned()),
        edit: workspace_edit,
    })
}

fn refuse(server: &Server, argument: &WriteBlockId, reason: String) -> lsp_server::ResponseError {
    let message = if argument.reference.is_some() {
        format!(
            "lsg lsp wrote neither the reference nor an id in {}: {reason}.",
            argument.path.display()
        )
    } else {
        format!(
            "lsg lsp wrote no id in {}: {reason}. The reference names an id no block writes yet.",
            argument.path.display()
        )
    };
    server.show(MessageType::WARNING, &message);
    failed(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder for one test under the system's temporary folder, removed when it drops.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("lsg-commands-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_same_file_added_twice_in_one_millisecond_gets_the_next_name() {
        let folder = Folder::new("same-millisecond");
        let source = folder.0.join("My photo.png");
        fs::write(&source, b"photo").unwrap();
        let root = folder.0.join("garden");
        let copy = || {
            let mut from = fs::File::open(&source).unwrap();
            copy_to_assets(&mut from, &root, "My photo.png", 7).unwrap()
        };
        let (first, second, third) = (copy(), copy(), copy());
        assert_eq!(first, Path::new("assets/My_photo_7_0.png"));
        assert_eq!(second, Path::new("assets/My_photo_7_1.png"));
        assert_eq!(third, Path::new("assets/My_photo_7_2.png"));
        for path in [first, second, third] {
            assert_eq!(fs::read(root.join(path)).unwrap(), b"photo");
        }
    }

    /// A reader that gives some bytes and then fails, as a connection that drops does.
    struct Cut(bool);

    impl std::io::Read for Cut {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            if std::mem::replace(&mut self.0, true) {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            buffer[..4].copy_from_slice(b"half");
            Ok(4)
        }
    }

    #[test]
    fn a_failed_read_leaves_no_partial_file() {
        let folder = Folder::new("failed-read");
        let root = folder.0.join("garden");
        let error = copy_to_assets(&mut Cut(false), &root, "cut.png", 7).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
        assert_eq!(fs::read_dir(root.join("assets")).unwrap().count(), 0);
    }
}
