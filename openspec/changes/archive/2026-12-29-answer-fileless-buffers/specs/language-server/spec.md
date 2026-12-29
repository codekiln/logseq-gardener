## ADDED Requirements

### Requirement: Answer a buffer the graph holds no file for

For `textDocument/hover`, `textDocument/definition`, `textDocument/references` and `textDocument/documentHighlight` on an open buffer the index holds no document for, such as the Journals view, or a buffer whose URI is not a `file:` URI under the garden root, the server SHALL read the buffer's current text as a page and answer as it does for a document of the index: the same summary, destinations, references and highlights for the same link, tag, embed, block reference, property key, `{{namespace …}}` macro, query or planning date. The buffer's text SHALL add no page, link or reference to the index. In ordinary text of such a buffer, find references SHALL answer null, because the buffer is no page. Logseq 0.10.15 draws each journal in its Journals view with the same block components as a page, so a link there shows the same preview on hover and opens the same page on a click ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)).

The pages a link leads to are the ones the existing definition, references and hover requirements decide, so the page cases of the Logseq parity rule are covered there and do not apply again here.

#### Scenario: Hover and definition in a buffer with no file

- **WHEN** a client opens `lsg://journals<root>` with `[[Fruit/Pear]]` and `((66f1a2b0-0000-4000-8000-000000000001))` in its text, and asks for hover and definition on them
- **THEN** the hover on `[[Fruit/Pear]]` holds the same Markdown as the hover on the same link in `pages/Recipes.md`, with the link's range in the buffer; the hover on the block reference shows the block with `1 reference`; and the definition of `[[Fruit/Pear]]` is the start of `pages/Fruit___Pear.md`

#### Scenario: References and highlights in a buffer with no file

- **WHEN** the same buffer names `[[Fruit/Pear]]` twice and the client asks for references and document highlights on it
- **THEN** the references are those of `[[Fruit/Pear]]` in `pages/Recipes.md`, none in the buffer, and the highlights mark both links in the buffer

#### Scenario: Plain text in a buffer with no file

- **WHEN** the client asks for hover, definition or references on plain text in the same buffer
- **THEN** each answer is null
