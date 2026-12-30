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
//! gets no link, as the missing file already has a warning. A link to a file outside `assets/`,
//! such as `[plan](../notes/plan.txt)`, works the same way: Logseq drops the leading `./` and
//! `../` and looks for the file from the graph's folder, so the server does too.
//!
//! A PDF highlight block, and each reference to one, links to its PDF with `#page=<n>`, as a
//! click on either opens the PDF at that page in Logseq. The Neovim plugin's `gx` tells the
//! reader the page.

use logseq_gardener_sdk::index::PdfLocation;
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
        .shared
        .index
        .timestamp_links(document)
        .into_iter()
        .filter_map(|link| {
            Some(DocumentLink {
                range: server.session.encoding.range(document, link.range),
                target: Some(link.target.parse::<Uri>().ok()?),
                tooltip: Some(format!("Play the video from {}", link.time)),
                data: None,
            })
        })
        .collect();
    let files = document
        .asset_links
        .iter()
        .map(|link| (link.range, &link.path))
        .chain(
            document
                .file_links
                .iter()
                .map(|link| (link.range, &link.path)),
        );
    links.extend(files.filter_map(|(range, path)| {
        if !server.shared.index.root().join(path).is_file() {
            return None;
        }
        Some(DocumentLink {
            range: server.session.encoding.range(document, range),
            target: Some(server.session.paths.uri(path).parse::<Uri>().ok()?),
            tooltip: Some(format!(
                "Open {}",
                path.to_string_lossy().replace('\\', "/")
            )),
            data: None,
        })
    }));
    links.extend(
        server
            .shared
            .index
            .pdf_highlight_links(document)
            .into_iter()
            .filter_map(|link| {
                let base = match &link.pdf {
                    PdfLocation::File(path) => server.session.paths.uri(path),
                    PdfLocation::Url(url) => url.split('#').next().unwrap_or(url).to_owned(),
                };
                Some(DocumentLink {
                    range: server.session.encoding.range(document, link.range),
                    target: Some(format!("{base}#page={}", link.page).parse::<Uri>().ok()?),
                    tooltip: Some(format!(
                        "Open {} at page {}",
                        link.pdf.file_name(),
                        link.page
                    )),
                    data: None,
                })
            }),
    );
    links.sort_by_key(|link| (link.range.start.line, link.range.start.character));
    Ok(links)
}
