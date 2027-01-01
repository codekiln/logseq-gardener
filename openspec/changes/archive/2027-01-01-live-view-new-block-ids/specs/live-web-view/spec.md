## ADDED Requirements

### Requirement: Draw a new block reference before the page is saved

The live view SHALL render each page it draws from a buffer with `render_text_with`, passing the text of every other open buffer, so a block reference shows a block whose `id::` only an unsaved buffer holds, as Logseq 0.10.15 shows the referenced block's text as soon as the reference is chosen ([`block-reference`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L866-L871)). When a buffer changes, the view SHALL also redraw each other page it shows from a buffer whose text names the id of a block whose lines or children the change wrote, gave an id or took one away, and each such page that holds an embed; it SHALL send a browser no update when the page draws the same as before.

Block references make no page, so the page cases of the Logseq parity rule don't apply.

#### Scenario: Reference a block on the same page

- **WHEN** the person types `((` in a block of `pages/Apple.md`, chooses another block of the page that has no id, and leaves the block
- **THEN** the browser shows the reference with the chosen block's text, with no notice that the change waits for a save

#### Scenario: Reference a block on another open page

- **WHEN** `pages/Pie.md` is open in Neovim, and the person references its block `- apple pie recipe`, which has no id, from a block of `pages/Apple.md`
- **THEN** the browser that shows `Apple` draws the reference as `apple pie recipe` before either page is saved

#### Scenario: The referenced block changes

- **WHEN** the person then edits the block `apple pie recipe` in the buffer of `pages/Pie.md`
- **THEN** the browser that shows `Apple` redraws the reference with the new text

#### Scenario: A change the reference doesn't show

- **WHEN** the person edits another block of `pages/Pie.md`
- **THEN** the browser that shows `Apple` gets no update

#### Scenario: A page embed of another open page

- **WHEN** `pages/Apple.md` embeds `[[Pie]]`, both are open, and the person edits `Pie`
- **THEN** the browser that shows `Apple` redraws the embed with the new text
