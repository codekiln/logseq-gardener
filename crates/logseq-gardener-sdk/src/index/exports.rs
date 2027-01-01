//! What a block reference or an embed shows when blocks are copied as text, OPML or HTML:
//! the garden's side of [`crate::block_export::ExportSource`].

use super::{GardenIndex, PageId};
use crate::block_export::{ExportSource, block_tree_content};
use crate::page_names::{page_alias_spellings, reference_key};

impl ExportSource for GardenIndex {
    /// The block Logseq gives the id, with its children, as Logseq's `block-uuid->ast` reads
    /// them.
    fn block_content(&self, id: &str) -> Option<String> {
        let location = self.block(id)?;
        block_tree_content(
            &location.document.document.source,
            location.site.block_start,
        )
    }

    /// The file of the page the name leads to, as Logseq's `get-page-content` reads it. As
    /// for an embed in the editor, a name that is another page's alias leads to no file.
    fn page_content(&self, name: &str) -> Option<String> {
        let PageId::Document(path) = self.page_id(name) else {
            return None;
        };
        let document = self.documents.get(&*path)?;
        let alias =
            page_alias_spellings(&document.document, document.title.as_deref().unwrap_or(""))
                .iter()
                .any(|alias| reference_key(alias) == reference_key(name));
        (!alias).then(|| document.document.source.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block_export::{ExportFormat, ExportOptions, export_blocks};

    #[test]
    fn references_and_embeds_come_from_the_garden() {
        let mut index = GardenIndex::empty(std::path::Path::new("garden"));
        assert!(
            index.set_buffer(
                "pages/Target.md".as_ref(),
                "- first\n- target\n  id:: 6571a0a0-0000-4000-8000-000000000001\n\t- child\n"
                    .to_owned()
            )
        );
        assert!(index.set_buffer(
            "pages/Other.md".as_ref(),
            "alias:: Nickname\n\n- one\n".to_owned()
        ));
        let content = "- see ((6571a0a0-0000-4000-8000-000000000001))\n- {{embed ((6571A0A0-0000-4000-8000-000000000001))}}\n- {{embed [[other]]}}\n- {{embed [[Nickname]]}}";
        assert_eq!(
            export_blocks(
                content,
                ExportFormat::Text,
                &ExportOptions::default(),
                &index
            ),
            "- see target\n- target\n  id:: 6571a0a0-0000-4000-8000-000000000001\n\t- child\n- one\n"
        );
    }
}
