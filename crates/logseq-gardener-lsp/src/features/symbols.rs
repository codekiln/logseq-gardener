//! `textDocument/documentSymbol` lists a page's block outline; `workspace/symbol` finds pages
//! and journals by a fuzzy name.

use logseq_gardener_sdk::index::{LineIndex, TreeBlock, block_tree};
use lsp_types::{
    DocumentSymbol, DocumentSymbolParams, DocumentSymbolResponse, Location, OneOf, Position, Range,
    SymbolKind, WorkspaceSymbol, WorkspaceSymbolParams, WorkspaceSymbolResponse,
};

use crate::dispatch::Answer;
use crate::features::folding::current_text;
use crate::server::Server;

/// The most symbols one `workspace/symbol` answer holds.
pub(crate) const LIMIT: usize = 100;

pub(crate) fn document_symbol(
    server: &mut Server,
    params: DocumentSymbolParams,
) -> Answer<Option<DocumentSymbolResponse>> {
    let Some(text) = current_text(server, params.text_document.uri.as_str()) else {
        return Ok(None);
    };
    let tree = block_tree(text);
    let lines = LineIndex::new(text);
    let symbols = tree
        .blocks
        .iter()
        .map(|block| symbol(server, text, &lines, block))
        .collect();
    Ok(Some(DocumentSymbolResponse::Nested(symbols)))
}

#[allow(deprecated)]
fn symbol(server: &Server, text: &str, lines: &LineIndex, block: &TreeBlock) -> DocumentSymbol {
    let position = |offset| server.session.encoding.position(text, lines, offset);
    let first_line_end = text[block.range.start..block.range.end]
        .find('\n')
        .map_or(block.range.end, |n| block.range.start + n);
    let name = match block.heading {
        Some(_) => block.first_line.trim_start_matches('#').trim_start(),
        None => block.first_line.as_str(),
    };
    DocumentSymbol {
        name: if name.trim().is_empty() {
            "(empty block)".to_owned()
        } else {
            name.to_owned()
        },
        detail: None,
        kind: match block.heading {
            Some(_) => SymbolKind::NAMESPACE,
            None => SymbolKind::STRING,
        },
        tags: None,
        deprecated: None,
        range: Range::new(position(block.range.start), position(block.range.end)),
        selection_range: Range::new(position(block.range.start), position(first_line_end)),
        children: Some(
            block
                .children
                .iter()
                .map(|child| symbol(server, text, lines, child))
                .collect(),
        ),
    }
}

pub(crate) fn workspace_symbol(
    server: &mut Server,
    params: WorkspaceSymbolParams,
) -> Answer<Option<WorkspaceSymbolResponse>> {
    let start = Range::new(Position::new(0, 0), Position::new(0, 0));
    let symbols = server
        .shared
        .index
        .search_pages(&params.query, LIMIT)
        .into_iter()
        .filter_map(|page| {
            let uri = server.session.paths.uri(&page.path).parse().ok()?;
            Some(WorkspaceSymbol {
                name: page.title,
                kind: if page.journal {
                    SymbolKind::EVENT
                } else {
                    SymbolKind::FILE
                },
                tags: None,
                container_name: page.alias,
                location: OneOf::Left(Location::new(uri, start)),
                data: None,
            })
        })
        .collect();
    Ok(Some(WorkspaceSymbolResponse::Nested(symbols)))
}
