## ADDED Requirements

### Requirement: Follow a link from the block editor with Logseq's keys

In the block editor of the live view, `Mod+O` and `Mod+Shift+O`, where Mod is Command on macOS and Control elsewhere, SHALL act on the link nearest the caret, as Logseq 0.10.15's `follow-link-under-cursor!` and `open-link-in-sidebar!` do ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1102-L1186)):

- The links SHALL be the page links `[[name]]`, the block references `((uuid))`, the tags, and for `Mod+O` also the web addresses that match `[^\s\(\[]+://[^\s\)\]]+`, in the editor's text. A tag SHALL be `#[[name]]`, or `#` followed by characters other than spaces that start with neither `#` nor `+`, at the start of the text or after a space; its name SHALL end before trailing `,`, `.`, `;`, `:`, `!`, `?` or `)`. A heading's `##` is no tag.
- A link SHALL score 0 when the caret is inside it or at either end, and otherwise minus its distance from the caret. The link with the highest score SHALL win. On a tie, the kind of link SHALL decide first, a page link before a block reference, a block reference before a tag and a tag before a web address, and among links of one kind the earlier SHALL win.
- With no link in the text, the key SHALL change nothing and the editor SHALL stay open.
- `Mod+O` on a web address SHALL open it in a new browser tab, send nothing, and leave the editor open.
- `Mod+O` on a page link, a tag or a block reference SHALL save the block's text with the edit request, as leaving the block does, and SHALL then click the link's element in the redrawn block, so the page opens as the requirement `Open the clicked page in Neovim` says, or the browser goes to the referenced block.
- `Mod+Shift+O` on a page link, a tag or a block reference SHALL save the block's text, SHALL Shift-click the link's element in the redrawn block, so the site's right sidebar opens the page or block, and SHALL open the editor again on the block at the same caret. Where the page has no right sidebar, `Mod+Shift+O` SHALL change nothing.
- A block reference's element SHALL be the block reference link whose address ends in `#block-` and the uuid. A page link's or tag's element SHALL be the one at the same position among the block's page links and tags, when the block draws as many of them as its text holds, with a page embed's header counting for its `[[name]]`. Otherwise it SHALL be the block's page link or tag whose text, without a leading `#`, is the link's name in any letter case.
- When the link has no element, such as a page the garden hides, the editor SHALL open again at the caret and the view SHALL say there is no page to open.

Logseq's command palette lists neither key, so the live view's palette SHALL NOT list them.

The keys use the addresses the site already gives each link, so they don't change which pages `lsg` knows, and the page cases of Logseq parity follow the requirement `Open the clicked page in Neovim`. Logseq 0.10.15 passes a block reference's uuid to `insert-first-page-block-if-not-exists!`, which opens or creates a page named after the uuid; the live view goes to the block instead, as a click on the reference does. Logseq binds the keys in [`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L214-L219).

#### Scenario: Follow a page link

- **WHEN** the person edits the block `- see [[Pear]]` with the caret inside `Pear` and presses `Mod+O`
- **THEN** the browser posts a visit to the route of `Pear`, loads that page, and Neovim opens `pages/Pear.md` while following is on

#### Scenario: Save the typed text first

- **WHEN** the person types ` and [[Pear]]` at the end of the block `- see` and presses `Mod+O`
- **THEN** Neovim's buffer holds `- see and [[Pear]]` before the browser loads the page of `Pear`

#### Scenario: The nearest of several links

- **WHEN** the block is `- [[Apple]] and #Pear` and the caret is just after `and`
- **THEN** `Mod+O` opens `Pear`, which is nearer the caret than `Apple`

#### Scenario: Follow a web address

- **WHEN** the caret is inside `https://example.com/` in the block editor and the person presses `Mod+O`
- **THEN** the address opens in a new tab, nothing is sent, and the editor stays open

#### Scenario: Follow a block reference

- **WHEN** the caret is on `((6790b2f4-0000-4000-8000-000000000001))` and the person presses `Mod+O`
- **THEN** the browser goes to the address of that block's link, ending in `#block-6790b2f4-0000-4000-8000-000000000001`

#### Scenario: Open a page in the sidebar

- **WHEN** the page has a right sidebar, the caret is on `[[Pear]]` and the person presses `Mod+Shift+O`
- **THEN** the right sidebar shows `Pear` and the editor is open on the block at the same caret

#### Scenario: No link in the block

- **WHEN** the block `- plain text`, or `- ## Heading`, is in the editor and the person presses `Mod+O`
- **THEN** nothing is sent and the editor stays open
