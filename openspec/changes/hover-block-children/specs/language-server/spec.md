## ADDED Requirements

### Requirement: Hover shows a block's children

On a block reference or a block embed, the hover SHALL list the blocks under the referenced block after the block's text and before the reference count, as Logseq 0.10.15's block reference preview shows them ([block.cljs#L929-L940](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L929-L940) renders `db/get-block-and-children` through `blocks-container`). Each block SHALL appear as a Markdown list item holding its first line without its dash, indented two spaces for each level below the referenced block, in document order. The children of a block with `collapsed:: true`, the referenced block included, SHALL be left out, as Logseq's preview hides them. After 10 blocks the list SHALL stop and say how many more blocks there are, as `1 more block` or `N more blocks`. A block with no children SHALL show no list.

The requirement concerns the blocks inside one page, so the page cases of the Logseq parity rule, such as aliases, journals and pages without a file, do not apply.

#### Scenario: A block with nested children

- **WHEN** a client hovers a reference to `Plan`, whose children are `Buy`, with a child `apples`, and `Cook`
- **THEN** the value shows `Plan`, then the list `- Buy`, `  - apples`, `- Cook`, then the reference count

#### Scenario: A collapsed child

- **WHEN** a client hovers a reference to a block one of whose children has `collapsed:: true`
- **THEN** the list shows the collapsed child and none of its children

#### Scenario: A collapsed block

- **WHEN** a client hovers a reference to a block that has `collapsed:: true`
- **THEN** the value shows no list of children

#### Scenario: A long list of children

- **WHEN** a client hovers a reference to a block with 13 children
- **THEN** the list shows the first 10 and then `3 more blocks`
