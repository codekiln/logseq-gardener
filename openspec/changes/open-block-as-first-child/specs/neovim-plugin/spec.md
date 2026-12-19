## MODIFIED Requirements

### Requirement: Outline editing keys in a Logseq graph buffer

Unless the option `editing` is `false`, a `markdown` buffer in a Logseq graph SHALL:

- start a new line from Enter, `o` or `O` with `- `, through `comments` holding `b:-` and `formatoptions` holding `r` and `o`, and indent it as follows:
  - after a block whose children are in a closed fold, at the folded block's indent, as Logseq's Enter does on a collapsed block;
  - after a block whose first child comes next, at that child's indent, so the new block is the block's first child, as Logseq 0.10.15's Enter does on a block with children ([editor.cljs#L428-L453](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L428-L453));
  - anywhere else, at the indent of the line the cursor was on;
- indent with tabs, as Logseq writes blocks, through `noexpandtab` and `shiftwidth=0`;
- indent with `<Tab>` and outdent with `<S-Tab>` the cursor's block with its children in insert mode, and the selected blocks in visual mode, as Logseq's Tab and Shift+Tab do; an active snippet keeps `<Tab>` for its next field;
- move the cursor's block with its children past the block before it with `<A-k>` and past the block after it with `<A-j>`, in normal, insert and visual mode, as Logseq's `mod+shift+up` and `mod+shift+down` do;
- leave Vim's insert-mode `<C-d>` and `<C-u>` as they are, so after Enter `<C-d>` outdents the new block and `<C-u>` deletes its `- `;
- wrap a block with `gq` at spaces outside links, block references, macros and inline code.

A line in a code fence or above the first block SHALL keep the key's LazyVim meaning. When blink.cmp is installed, its insert-mode `<Tab>` SHALL fall back to the Logseq graph's `<Tab>` when blink.cmp has nothing to do.

#### Scenario: A new block under a block with children

- **WHEN** the cursor is on a top-level block with one child, and the user presses `o` and types `New`
- **THEN** `- New` sits one tab deeper, as the block's first child, and the child follows it at the same level

#### Scenario: A new block after a block without children

- **WHEN** the cursor is on a block with no children, and the user presses `o`
- **THEN** the new block is at the same level as that block

#### Scenario: A new block after a closed fold

- **WHEN** the cursor is on a top-level block whose children are in a closed fold, and the user presses `o`
- **THEN** the new block comes after the children, at the top level

#### Scenario: Indent a block with its children

- **WHEN** the cursor is in insert mode on a top-level block with one child, after a sibling block, and the user presses `<Tab>`
- **THEN** the block and its child are each one tab deeper, under the sibling

#### Scenario: Move a block with its children

- **WHEN** the cursor is on the second of two top-level blocks, which has a child, and the user presses `<A-k>`
- **THEN** that block and its child come before the first block

#### Scenario: A code fence

- **WHEN** the cursor is on a line inside a code fence and the user presses `<A-j>`
- **THEN** the line moves down one line, as LazyVim's `<A-j>` does
