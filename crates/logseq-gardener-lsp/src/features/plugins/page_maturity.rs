//! `page-maturity`'s server part: completion of the three stages after `maturity::` in a
//! page's first property block, hover text that repeats the published label's description,
//! a hint on a value the site would not label, and `lsg.pageMaturity`, which answers a page's
//! stage for the Neovim part. The SDK's [`maturity_stage`] decides which value is a stage, as
//! it does for the site label.
//!
//! `public:: false` and namespace selection decide only what gets published, so nothing here
//! reads them. A garden that hides `maturity` with `:block-hidden-properties` keeps the stage
//! off its site, so the hint is skipped there.

use logseq_gardener_sdk::first_party::{
    FirstParty, MATURITY_STAGES, maturity_label, maturity_stage,
};
use logseq_gardener_sdk::index::{CompletionKind, IndexedDocument, PropertyLine};
use lsp_types::{
    CompletionItem, CompletionItemKind, CompletionTextEdit, Diagnostic, DiagnosticSeverity,
    NumberOrString, Range, TextEdit,
};
use serde_json::{Value, json};

use super::CompletionAt;
use crate::dispatch::{Answer, invalid};
use crate::server::Server;

const KEY: &str = "maturity";

/// The page's own `maturity::` line that holds `offset`, from the key to the end of the line.
fn line_at(document: &IndexedDocument, offset: usize) -> Option<&PropertyLine> {
    let source = document.source();
    document
        .page_property_lines()
        .filter(|line| line.key == KEY)
        .find(|line| {
            let end = source[line.key_range.start..]
                .find('\n')
                .map_or(source.len(), |at| line.key_range.start + at);
            line.key_range.start <= offset && offset <= end
        })
}

/// The page's `maturity::` line, the last one when the key repeats, as Logseq reads it.
fn page_line(document: &IndexedDocument) -> Option<&PropertyLine> {
    document
        .page_property_lines()
        .filter(|line| line.key == KEY)
        .last()
}

pub(super) fn completion(at: &CompletionAt<'_>) -> Vec<CompletionItem> {
    let CompletionKind::PropertyValue { key } = &at.context.kind else {
        return Vec::new();
    };
    if !key.eq_ignore_ascii_case(KEY) {
        return Vec::new();
    }
    if at
        .document
        .and_then(|document| line_at(document, at.offset))
        .is_none()
    {
        return Vec::new();
    }
    let typed = at.context.typed.trim().to_lowercase();
    MATURITY_STAGES
        .into_iter()
        .filter(|stage| stage.starts_with(&typed))
        .filter_map(|stage| {
            let (name, description) = maturity_label(stage)?;
            let space = if at.context.needs_space { " " } else { "" };
            Some(CompletionItem {
                label: stage.to_owned(),
                kind: Some(CompletionItemKind::VALUE),
                detail: Some(format!("{name}: {description}")),
                filter_text: Some(at.typed.to_owned()),
                sort_text: Some(format!("z{stage}")),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit {
                    range: at.range,
                    new_text: format!("{space}{stage}"),
                })),
                ..CompletionItem::default()
            })
        })
        .collect()
}

pub(super) fn hover(
    server: &Server,
    document: &IndexedDocument,
    offset: usize,
) -> Option<(String, Range)> {
    // Only the line Logseq reads, the last when the key repeats, has the page's stage.
    let line = line_at(document, offset)
        .filter(|line| Some(*line) == page_line(document))
        .filter(|line| line.value_range.start <= offset && offset <= line.value_range.end)?;
    let stage = maturity_stage(&line.value)?;
    let (name, description) = maturity_label(stage)?;
    Some((
        format!("**{name}**: {description}\n\n*page-maturity stage*"),
        server.session.encoding.range(document, line.value_range),
    ))
}

pub(super) fn diagnostics(server: &Server, document: &IndexedDocument) -> Vec<Diagnostic> {
    let hidden = server
        .shared
        .index
        .settings()
        .hidden_properties
        .iter()
        .any(|hidden| hidden.eq_ignore_ascii_case(KEY));
    if hidden {
        return Vec::new();
    }
    // The site reads the last line when the key repeats, so only that line gets a hint.
    page_line(document)
        .into_iter()
        .filter(|line| !line.value.is_empty())
        .filter(|line| maturity_stage(&line.value).is_none())
        .map(|line| Diagnostic {
            range: server.session.encoding.range(document, line.value_range),
            severity: Some(DiagnosticSeverity::HINT),
            code: Some(NumberOrString::String(FirstParty::PageMaturity.id().to_owned())),
            source: Some("lsg".to_owned()),
            message: "The published page shows no stage label for this value. page-maturity knows one of seedling, budding and evergreen".to_owned(),
            ..Diagnostic::default()
        })
        .collect()
}

/// `lsg.pageMaturity <uri>`: the stage the page's `maturity::` value names, as
/// `{ "stage", "name", "description" }`, or null.
pub(super) fn command(server: &Server, name: &str, arguments: &[Value]) -> Answer<Option<Value>> {
    let Some(Value::String(uri)) = arguments.first() else {
        return Err(invalid(format!(
            "{name} takes the URI of a page as its argument"
        )));
    };
    let stage = server
        .open_document(uri)
        .and_then(page_line)
        .and_then(|line| maturity_stage(&line.value));
    Ok(Some(
        match stage.and_then(|stage| Some((stage, maturity_label(stage)?))) {
            Some((stage, (name, description))) => {
                json!({ "stage": stage, "name": name, "description": description })
            }
            None => Value::Null,
        },
    ))
}
