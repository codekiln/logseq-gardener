//! `textDocument/documentLink`: a link from each `{{youtube-timestamp …}}` to its YouTube
//! video at that time, and from each link or image to a file in `assets/` to that file.
//!
//! Neovim 0.12's `gx` opens the target of a document link under the cursor, so `gx` on a
//! timestamp plays the video from that point in the browser, as a click on the timestamp
//! seeks the video in Logseq. A video that an `{{embed …}}` shows counts, as Logseq draws the
//! embedded blocks in the page.
//!
//! `gx` on a link such as `[report](../assets/report.pdf)` would otherwise hand `../assets/…` to
//! the system, which resolves it from Neovim's working directory. Logseq resolves it from the
//! garden, so the server answers with the file's own `file:` URI. A file that does not exist
//! gets no link, as the missing file already has a warning.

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
    let mut links: Vec<DocumentLink> = server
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
        .collect();
    links.extend(document.asset_links.iter().filter_map(|link| {
        if !server.index.root().join(&link.path).is_file() {
            return None;
        }
        Some(DocumentLink {
            range: server.encoding.range(document, link.range),
            target: Some(server.paths.uri(&link.path).parse::<Uri>().ok()?),
            tooltip: Some(format!(
                "Open {}",
                link.path.to_string_lossy().replace('\\', "/")
            )),
            data: None,
        })
    }));
    Ok(links)
}
