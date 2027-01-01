## Context

The live view's block editor is a text field. Enter, Tab and the other outline keys each send one edit request with the editor's text, and `lsg lsp` writes the result as one `workspace/applyEdit`, which Neovim records as one undo step. A paste takes the browser's default, so a copied outline lands as literal lines in one block.

Logseq 0.10.15's `paste-copied-text` ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L177)) decides in this order:

1. Text with a line that matches `^\s*(?:[-+*]|#+)\s+` (`markdown-blocks?`, [L101-L103](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L101-L103)) is parsed as Markdown blocks and inserted by `paste-text-parseable`.
2. Otherwise, text with a blank line is split into paragraphs at each run of blank lines, each paragraph trimmed and given a `- ` bullet, and the result inserted as blocks (`paste-segmented-text`, [L34-L47](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L34-L47)).
3. Otherwise the text replaces the selection at the caret.

Inside a code block, the text always goes in at the caret ([L210-L217](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L210-L217)). `paste-blocks` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2013-L2078)) saves the edited block, then places the pasted blocks: in place of the edited block when its text is blank, it has no children or only one block is pasted, and nothing references it; as its first children when it has children; and otherwise right after it at its level. The block keeps its text; the caret's place in it doesn't matter. Logseq then edits the last pasted block at its end (`edit-last-block-after-inserted!`, [L1998-L2006](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1998-L2006)).

This change leaves out what the live view has no source for: HTML on the clipboard, which Logseq converts to Markdown first; blocks copied inside Logseq, which travel in a clipboard format of Logseq's own; files; and the URL rules, which wrap a video or tweet link in a macro and turn a URL pasted over selected text into a link.

## Goals / Non-Goals

**Goals:**

- Pasting an outline, paragraphs or a single line in the block editor gives the blocks Logseq 0.10.15 gives, with nesting kept, in one undo step in Neovim.

**Non-Goals:**

- Pasting HTML as Markdown blocks, such as a list copied from a web page. Logseq converts it with its HTML parser; the live view would need a converter of its own.
- Pasting a URL as a link or a `{{video}}` macro, as Logseq's URL rules do.

## Decisions

### The browser decides whether a paste makes blocks, and `lsg lsp` writes them

The browser must decide during the paste event whether to stop the default paste, so it runs Logseq's two tests on the clipboard's plain text: `markdown-blocks?` and a run of blank lines. Logseq's `\s+` after the marker also matches the line's end, so a bare `-` counts; both sides count only spaces and tabs as indentation, so the browser and `lsg lsp` agree on every paste, and a paste of blank lines alone keeps the default. Only then does it send an edit request with `action: "paste"`, the editor's text as `content` and the pasted text as `rest`, the field Enter uses for the text after the cursor. Text that passes neither test, and any paste inside a code fence, keeps the browser's default paste, which replaces the selection at the caret as Logseq's does. Building the blocks in Rust keeps the outline code in one place with Enter's and lets the tests run without a browser.

### Turn the pasted text into blocks as Logseq's parser does for the common shapes

`lsg lsp` reads the pasted text, with `\r\n` taken as `\n`, as a list of blocks with a depth each:

- Paragraph text, which fails `markdown-blocks?`, is split at each run of blank lines, and each trimmed paragraph becomes a top-level block as written, so a code fence in it keeps its lines. Logseq instead gives each paragraph a `- ` bullet and parses the result again, and it skips the bullet when the paragraph holds `-` and whitespace anywhere, since its test `#"\s*-\s+"` isn't anchored to the start ([L41-L45](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L41-L45)). Text that fails `markdown-blocks?` has no bullet at the start of a line, so a block for each paragraph is what Logseq's parse would make of it in the common case.
- A line whose text, after its indentation, starts with `-`, `*` or `+` and then a space, a tab or the line's end starts a block, and the marker and the space after it are left out of the block's text. A line with no indentation that starts with `#` signs and a space starts a block that keeps the heading, as Logseq makes a heading its own block.
- Other lines continue the block above, without as many columns of indentation as the block's bullet has plus two, a tab counting four. Lines before the first bullet form a block of their own. Blank lines at the end of a block are dropped.
- A block's depth comes from its indentation, with a tab as four columns: a block indented past the block above is its child, and otherwise it is a sibling of the nearest block above with the same or less indentation. A block indented less than the first block is at the top.

Logseq's mldoc parser accepts more Markdown than these rules, such as a numbered list or a block that holds a fenced code block with `-` lines. A fence is honoured: a line inside a fence that starts with `-` continues the block. Other shapes come out as text of the block above, which a person can still fix by hand.

### Place the blocks as `paste-blocks` does

The edited block first takes the editor's text, as every edit does, with any selected text kept: Logseq's block paste doesn't delete the selection either. The pasted blocks then go:

- **In place of the block**, at its indentation, when its text is blank, it has no `id::` line and it has no children or only one block is pasted. Logseq also requires that nothing references the block; a block with no `id::` line can't be referenced by `((uuid))`, so the `id::` test stands in for Logseq's query of references.
- **As its first children**, at its first child's indentation, when it has children, also when it is collapsed: `insert-blocks` adds them under a collapsed block without opening it.
- **Right after it** at its indentation otherwise, before blank lines that follow it, as Enter's new block goes.

A pasted block at depth *d* gets *d* tabs more than the first pasted block, as Logseq and the Neovim keys indent with tabs. A blank block with children that receives more than one pasted block keeps its place and gets them as first children; Logseq instead pastes after the block above it, which needs a block above and adds little.

### Open the editor at the end of the last pasted block

A `landed` answer names the line of the last pasted block, and the browser opens the editor there at the end of its text, as `edit-last-block-after-inserted!` does. Under a collapsed block that line isn't drawn, so no editor opens.

## Risks / Trade-offs

- [The parsing rules differ from mldoc's for some Markdown] → The common shapes, `-` outlines copied from Logseq, Markdown lists and paragraphs, are covered by tests; other shapes keep their text, so nothing is lost.
