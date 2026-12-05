//! `textDocument/documentLink`: a link from each `{{youtube-timestamp …}}` to its YouTube
//! video at that time.
//!
//! Neovim 0.12's `gx` opens the target of a document link under the cursor, so `gx` on a
//! timestamp plays the video from that point in the browser, as a click on the timestamp
//! seeks the video in Logseq. A video that an `{{embed …}}` shows counts, as Logseq draws the
//! embedded blocks in the page.

use lsp_types::{DocumentLink, DocumentLinkParams, Uri};

use crate::dispatch::Answer;
use crate::server::Server;

pub(crate) fn document_link(
    server: &mut Server,
    params: DocumentLinkParams,
) -> Answer<Vec<DocumentLink>> {
    let Some(document) = server.document(params.text_document.uri.as_str()) else {
        return Ok(Vec::new());
    };
    Ok(server
        .index
        .timestamp_links(document)
        .into_iter()
        .filter_map(|link| {
            Some(DocumentLink {
                range: server.encoding.range(document, link.range),
                target: Some(link.target.parse::<Uri>().ok()?),
                tooltip: Some(format!("Play the video from {}", link.time)),
                data: None,
            })
        })
        .collect())
}
