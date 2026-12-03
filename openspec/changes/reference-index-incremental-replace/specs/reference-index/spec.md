## MODIFIED Requirements

### Requirement: Rebuild per changed document

The index SHALL be built from one contribution per document, so that replacing one document's contribution gives the same answers as rebuilding the whole index. Replacing a contribution SHALL update only the linked references, unlinked mentions and tagged pages that the old or the new contribution supplies, leaving the entries of every other document as they are.

#### Scenario: One file changes
- **WHEN** one document's references change and only its contribution is replaced
- **THEN** every answer equals the answer of a full rebuild

#### Scenario: Several replacements in turn
- **WHEN** a document in the middle of the index changes its links, mentions and `tags::`, and other documents are replaced after it
- **THEN** after each replacement the linked references, unlinked mentions and tagged pages equal those of a full rebuild, including the order of tagged pages whose titles tie

#### Scenario: Query after an edit
- **WHEN** `gr` runs on a `{{query [[mise]]}}` in an unsaved buffer of the encode garden right after an edit to that buffer
- **THEN** the answer takes about as long as the same request without an edit
