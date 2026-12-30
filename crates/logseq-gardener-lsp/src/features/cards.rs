//! Flashcard review commands. `lsg.cardDecks` answers with each `{{cards}}` deck and `All`,
//! with due and total counts. `lsg.deckCards` answers with a deck's due cards in Logseq's
//! order and the text a review shows. `lsg.scoreCard` scores one card as Logseq 0.10.15
//! does: it sends the edit of the card's six `card-*` lines to the editor and writes
//! `logseq/srs-of-matrix.edn`. `lsg.resetCard` writes the values of Logseq's Reset into a
//! card the same way. `lsg.deckCards` with `all` answers every card, as preview mode shows.
//! `lsg.writeReviewSummary` writes Logseq's `Summary: …` block under a `{{cards}}` block at
//! the end of a review opened from it.

use std::fs;
use std::path::{Path, PathBuf};

use logseq_gardener_sdk::card_schedule::{
    MATRIX_FILE, Matrix, ReviewCounts, Score, reset_properties, score_card,
};
use logseq_gardener_sdk::cards::Schedule;
use logseq_gardener_sdk::index::{
    CardEdit, CardRefusal, LineIndex, card_properties, card_property_edit, review_summary_edit,
};
use lsp_types::{MessageType, Position, Range, TextDocumentIdentifier, TextEdit};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::clock;
use crate::dispatch::{Answer, failed, invalid};
use crate::features::commands::{open_buffer, send_edits};
use crate::server::Server;

pub(crate) const CARD_DECKS: &str = "lsg.cardDecks";
pub(crate) const DECK_CARDS: &str = "lsg.deckCards";
pub(crate) const SCORE_CARD: &str = "lsg.scoreCard";
pub(crate) const RESET_CARD: &str = "lsg.resetCard";
pub(crate) const WRITE_REVIEW_SUMMARY: &str = "lsg.writeReviewSummary";

fn now_ms() -> i64 {
    clock::unix_millis() as i64
}

/// The optional argument of `lsg.cardDecks`: a text document and a position in it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CardDecks {
    text_document: TextDocumentIdentifier,
    position: Position,
}

/// Each deck and `All`, with due and total counts at the server's current time. With a text
/// document and a position, the answer's `here` names the deck of the `{{cards}}` block at
/// the position, or is null, and `hereBlock` gives that block's address.
pub(crate) fn card_decks(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let at: Option<CardDecks> = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok());
    let here = at.and_then(|at| {
        let uri = at.text_document.uri.as_str();
        let path = server.session.paths.relative_uri(uri)?;
        let document = server.document(uri)?;
        let offset = server
            .session
            .encoding
            .document_offset(document, at.position);
        server
            .shared
            .index
            .deck_block_at(&path, offset)
            .map(|deck| (path, deck))
    });
    let here_block = here.as_ref().map(|(path, deck)| {
        json!({ "path": path, "blockStart": deck.block_start, "firstLine": deck.first_line })
    });
    let here = here.map(|(_, deck)| deck.query);
    let decks = server.shared.index.card_decks(
        &mut server.shared.queries,
        clock::today(),
        now_ms().div_euclid(1_000),
    );
    let decks: Vec<Value> = decks
        .iter()
        .map(|deck| json!({ "query": deck.query, "due": deck.due, "total": deck.total }))
        .collect();
    Ok(Some(
        json!({ "decks": decks, "here": here, "hereBlock": here_block }),
    ))
}

#[derive(Debug, Deserialize)]
struct DeckCards {
    deck: String,
    /// Every card of the deck, due or not, as Logseq's preview mode shows them.
    #[serde(default)]
    all: bool,
}

/// The due cards of a deck, or with `all` its every card, with what a review shows of each.
pub(crate) fn deck_cards(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: DeckCards = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| invalid(format!("{DECK_CARDS} takes one argument with deck")))?;
    let review = server
        .shared
        .index
        .deck_review(
            &mut server.shared.queries,
            &argument.deck,
            argument.all,
            clock::today(),
            now_ms().div_euclid(1_000),
        )
        .map_err(|failure| {
            failed(format!(
                "the deck {} does not read: {failure}",
                argument.deck
            ))
        })?;
    let cards: Vec<Value> = review
        .cards
        .iter()
        .map(|card| {
            json!({
                "uri": server.session.paths.uri(&card.path),
                "path": card.path,
                "blockStart": card.block_start,
                "firstLine": card.first_line,
                "breadcrumb": card.breadcrumb,
                "front": card.front,
                "back": card.back,
                "cloze": card.cloze,
            })
        })
        .collect();
    Ok(Some(json!({
        "deck": argument.deck,
        "total": review.total,
        "nextDue": review.next_due,
        "cards": cards,
    })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScoreCard {
    path: PathBuf,
    block_start: usize,
    first_line: String,
    score: i64,
}

/// The argument of `lsg.resetCard`: the card's address, as `lsg.scoreCard` takes it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResetCard {
    path: PathBuf,
    block_start: usize,
    first_line: String,
}

/// The argument of `lsg.writeReviewSummary`: the `{{cards}}` block's address and the review's
/// counts.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WriteReviewSummary {
    path: PathBuf,
    block_start: usize,
    first_line: String,
    cards: usize,
    forgotten: usize,
    hard: usize,
    remembered: usize,
}

/// The text of a card's file the reader sees: the open buffer's, or the indexed file's, with
/// the buffer's URI and version.
fn card_text(server: &Server, path: &Path) -> Result<(String, Option<i32>, String), String> {
    match open_buffer(server, path) {
        Some((open_uri, version)) => match server.session.buffers.get(&open_uri) {
            Some(text) => Ok((open_uri.clone(), Some(version), text.clone())),
            None => Err("the card's buffer has no text".to_owned()),
        },
        None => match server.shared.index.document(path) {
            Some(document) => Ok((
                server.session.paths.uri(path),
                None,
                document.source().to_owned(),
            )),
            None => Err(format!("{} is not in the garden", path.display())),
        },
    }
}

/// The edits that write `properties` into the card, and the card's bullet start.
fn card_edits(
    server: &Server,
    text: &str,
    block_start: usize,
    first_line: &str,
    properties: &[(&str, String)],
) -> Result<(usize, Vec<TextEdit>), String> {
    let edit = card_property_edit(text, block_start, first_line, properties)
        .map_err(|refusal| refusal.to_string())?;
    Ok(text_edits(server, text, edit))
}

/// The SDK's edit as LSP text edits, with the block's bullet start.
fn text_edits(server: &Server, text: &str, edit: CardEdit) -> (usize, Vec<TextEdit>) {
    let lines = LineIndex::new(text);
    let edits = edit
        .replacements
        .iter()
        .map(|replacement| TextEdit {
            range: Range::new(
                server
                    .session
                    .encoding
                    .position(text, &lines, replacement.range.start),
                server
                    .session
                    .encoding
                    .position(text, &lines, replacement.range.end),
            ),
            new_text: replacement.text.clone(),
        })
        .collect();
    (edit.block_start, edits)
}

/// Score a card: compute its schedule as Logseq does, send the edit of its `card-*` lines to
/// the editor, and write the matrix file. Refuses, changing nothing, when the card is no
/// longer in its file or the matrix file does not read.
pub(crate) fn score_card_command(
    server: &mut Server,
    arguments: Vec<Value>,
) -> Answer<Option<Value>> {
    let takes = || {
        invalid(format!(
            "{SCORE_CARD} takes one argument with path, blockStart, firstLine and score 1, 3 or 5"
        ))
    };
    let argument: ScoreCard = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(takes)?;
    let score = Score::from_quality(argument.score).ok_or_else(takes)?;
    let refuse = |server: &Server, reason: String| {
        let message = format!("lsg lsp scored no card: {reason}.");
        server.show(MessageType::WARNING, &message);
        failed(message)
    };

    let (uri, version, text) =
        card_text(server, &argument.path).map_err(|reason| refuse(server, reason))?;
    let matrix_path = server.session.paths.root().join(MATRIX_FILE);
    let matrix = match read_matrix(&matrix_path) {
        Ok(matrix) => matrix,
        Err(reason) => return Err(refuse(server, reason)),
    };
    let (_, properties) = card_properties(&text, argument.block_start, &argument.first_line)
        .map_err(|refusal| refuse(server, refusal.to_string()))?;
    let schedule = Schedule::from_properties(&properties);
    let now = now_ms();
    let (values, next_matrix) = score_card(
        &schedule,
        score,
        now,
        clock::next_local_midnight_millis(now),
        &matrix,
        server.shared.index.srs_settings(),
    );
    let (block_start, edits) = card_edits(
        server,
        &text,
        argument.block_start,
        &argument.first_line,
        &values.properties(),
    )
    .map_err(|reason| refuse(server, reason))?;
    // No label: a review scores card after card, and the window shows each result.
    send_edits(server, &uri, version, edits, "")?;
    if let Err(error) = write_matrix(&matrix_path, &next_matrix) {
        let message =
            format!("lsg lsp scheduled the card but could not write {MATRIX_FILE}: {error}");
        server.show(MessageType::WARNING, &message);
    }
    Ok(Some(json!({
        "uri": uri,
        "nextSchedule": values.next_schedule,
        "blockStart": block_start,
        "matrix": matrix_path,
    })))
}

/// Reset a card as Logseq's Reset does: send the edit that writes the six reset values into
/// its `card-*` lines, and leave the matrix file alone. Refuses, changing nothing, when the
/// card is no longer in its file.
pub(crate) fn reset_card_command(
    server: &mut Server,
    arguments: Vec<Value>,
) -> Answer<Option<Value>> {
    let argument: ResetCard = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{RESET_CARD} takes one argument with path, blockStart and firstLine"
            ))
        })?;
    let refuse = |server: &Server, reason: String| {
        let message = format!("lsg lsp reset no card: {reason}.");
        server.show(MessageType::WARNING, &message);
        failed(message)
    };
    let (uri, version, text) =
        card_text(server, &argument.path).map_err(|reason| refuse(server, reason))?;
    let (block_start, edits) = card_edits(
        server,
        &text,
        argument.block_start,
        &argument.first_line,
        &reset_properties(),
    )
    .map_err(|reason| refuse(server, reason))?;
    send_edits(server, &uri, version, edits, "")?;
    Ok(Some(json!({ "uri": uri, "blockStart": block_start })))
}

/// Write Logseq's review summary as the first child of a `{{cards}}` block, through the
/// editor, with today's journal title. Refuses, changing nothing, when the block is no longer
/// in its file.
pub(crate) fn write_review_summary_command(
    server: &mut Server,
    arguments: Vec<Value>,
) -> Answer<Option<Value>> {
    let argument: WriteReviewSummary = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| {
            invalid(format!(
                "{WRITE_REVIEW_SUMMARY} takes one argument with path, blockStart, firstLine, \
                 cards, forgotten, hard and remembered"
            ))
        })?;
    let refuse = |server: &Server, reason: String| {
        let message = format!("lsg lsp wrote no review summary: {reason}.");
        server.show(MessageType::WARNING, &message);
        failed(message)
    };
    let (uri, version, text) =
        card_text(server, &argument.path).map_err(|reason| refuse(server, reason))?;
    let counts = ReviewCounts {
        cards: argument.cards,
        forgotten: argument.forgotten,
        hard: argument.hard,
        remembered: argument.remembered,
    };
    let title = server.shared.index.journal_title(clock::today());
    let edit = review_summary_edit(
        &text,
        argument.block_start,
        &argument.first_line,
        &counts.summary_lines(&title),
    )
    .map_err(|refusal| {
        let reason = match refusal {
            CardRefusal::Gone { first_line } => {
                format!("the block \"{first_line}\" is no longer in the file")
            }
            CardRefusal::Ambiguous { first_line } => format!(
                "the block \"{first_line}\" moved, and more than one block now reads that way"
            ),
        };
        refuse(server, reason)
    })?;
    let (block_start, edits) = text_edits(server, &text, edit);
    send_edits(server, &uri, version, edits, "")?;
    Ok(Some(json!({ "uri": uri, "blockStart": block_start })))
}

fn read_matrix(path: &Path) -> Result<Matrix, String> {
    match fs::read_to_string(path) {
        Ok(text) => Matrix::parse(&text).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Matrix::default()),
        Err(error) => Err(format!("{MATRIX_FILE} could not be read: {error}")),
    }
}

/// Write the matrix through a file beside it, so a reader never sees half a matrix.
fn write_matrix(path: &Path, matrix: &Matrix) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let partial = path.with_extension("edn.lsg-partial");
    fs::write(&partial, matrix.to_edn())?;
    fs::rename(&partial, path)
}
