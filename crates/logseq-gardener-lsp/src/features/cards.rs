//! Flashcard review commands. `lsg.cardDecks` answers with each `{{cards}}` deck and `All`,
//! with due and total counts. `lsg.deckCards` answers with a deck's due cards in Logseq's
//! order and the text a review shows. `lsg.scoreCard` scores one card as Logseq 0.10.15
//! does: it sends the edit of the card's six `card-*` lines to the editor and writes
//! `logseq/srs-of-matrix.edn`.

use std::fs;
use std::path::{Path, PathBuf};

use logseq_gardener_sdk::card_schedule::{MATRIX_FILE, Matrix, Score, score_card};
use logseq_gardener_sdk::cards::Schedule;
use logseq_gardener_sdk::index::{LineIndex, card_properties, card_property_edit};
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
/// the position, or is null.
pub(crate) fn card_decks(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let at: Option<CardDecks> = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok());
    let here = at.and_then(|at| {
        let uri = at.text_document.uri.as_str();
        let path = server.paths.relative_uri(uri)?;
        let document = server.document(uri)?;
        let offset = server.encoding.document_offset(document, at.position);
        server.index.deck_at(&path, offset)
    });
    let decks = server.index.card_decks(
        &mut server.queries,
        clock::today(),
        now_ms().div_euclid(1_000),
    );
    let decks: Vec<Value> = decks
        .iter()
        .map(|deck| json!({ "query": deck.query, "due": deck.due, "total": deck.total }))
        .collect();
    Ok(Some(json!({ "decks": decks, "here": here })))
}

#[derive(Debug, Deserialize)]
struct DeckCards {
    deck: String,
}

/// The due cards of a deck, with what a review shows of each.
pub(crate) fn deck_cards(server: &mut Server, arguments: Vec<Value>) -> Answer<Option<Value>> {
    let argument: DeckCards = arguments
        .into_iter()
        .next()
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(|| invalid(format!("{DECK_CARDS} takes one argument with deck")))?;
    let review = server
        .index
        .deck_review(
            &mut server.queries,
            &argument.deck,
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
                "uri": server.paths.uri(&card.path),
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

    // The text the reader sees: the open buffer's, or the indexed file's.
    let open = open_buffer(server, &argument.path);
    let (uri, version, text) = match &open {
        Some((open_uri, version)) => match server.buffers.get(open_uri) {
            Some(text) => (open_uri.clone(), Some(*version), text.clone()),
            None => return Err(refuse(server, "the card's buffer has no text".to_owned())),
        },
        None => match server.index.document(&argument.path) {
            Some(document) => (
                server.paths.uri(&argument.path),
                None,
                document.source().to_owned(),
            ),
            None => {
                let reason = format!("{} is not in the garden", argument.path.display());
                return Err(refuse(server, reason));
            }
        },
    };

    let matrix_path = server.paths.root().join(MATRIX_FILE);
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
        server.index.srs_settings(),
    );
    let properties = values.properties();
    let edit = card_property_edit(
        &text,
        argument.block_start,
        &argument.first_line,
        &properties,
    )
    .map_err(|refusal| refuse(server, refusal.to_string()))?;

    let lines = LineIndex::new(&text);
    let edits = edit
        .replacements
        .iter()
        .map(|replacement| TextEdit {
            range: Range::new(
                server
                    .encoding
                    .position(&text, &lines, replacement.range.start),
                server
                    .encoding
                    .position(&text, &lines, replacement.range.end),
            ),
            new_text: replacement.text.clone(),
        })
        .collect();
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
        "blockStart": edit.block_start,
        "matrix": matrix_path,
    })))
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
