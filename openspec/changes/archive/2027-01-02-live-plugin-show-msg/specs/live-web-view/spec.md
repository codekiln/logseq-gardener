## ADDED Requirements

### Requirement: Notices at the top right

The live view SHALL draw notices in a stack fixed at the top right of the window, above the page and its menus, as Logseq 0.10.15 draws its notifications ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L246-L327)). Each notice SHALL show an icon for its status, `success`, `warning`, `error` or information, in the site's colors, its text with line breaks kept, and a close button labelled `Close`. A new notice SHALL go below the notices already shown. When more than one notice shows, the stack SHALL start with a `Clear all` button that closes every notice. An `error` notice SHALL have the role `alert` and every other notice the role `status`, so a screen reader announces it. Notices SHALL stay on screen while the page redraws.

A result the view shows for no block, such as the browser refusing the clipboard for Copy page URL, or a page menu item that didn't land, SHALL show as a `warning` notice that closes after 6 seconds, in place of the box above the page. The box above the page SHALL keep showing the view's lasting states: why the newest text waits for a save, and a lost connection to Neovim.

#### Scenario: The clipboard refuses Copy page URL

- **WHEN** the browser refuses to write the clipboard and the person chooses Copy page URL in More
- **THEN** a warning notice at the top right says the browser refused to write the clipboard, and it closes after 6 seconds

#### Scenario: Several notices

- **WHEN** two notices show and the person clicks `Clear all`
- **THEN** both notices close and the `Clear all` button goes

## MODIFIED Requirements

### Requirement: Make a template from the block menu

In the live view, the block menu SHALL hold Make a Template after Delete and before Make a Flashcard, as Logseq 0.10.15's `block-template` draws it in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L110-L165). The selection menu SHALL NOT hold it, as Logseq's does not. Choosing it SHALL replace the item, inside the open menu, with Logseq's form: the text "What's the template's name?", a name field that takes the focus, and a Submit button. When the block has children, the form SHALL also show the switch "Including the parent block in the template?", on by default. `Enter` in the name field SHALL do nothing, as in Logseq, whose shortcuts the form turns off; `Tab` SHALL move through the form, and `Escape`, or the focus leaving the menu, SHALL close the menu.

Submit SHALL trim the name and do nothing when it is blank. Otherwise it SHALL send the edit action `template` with `template`, the name, and `including_parent`, `false` only when the switch is shown and off. The edit request SHALL:

- answer `exists`, with no edit, when a block of the garden already writes `template::` with the name in any letter case, as Logseq's `template-exists?` compares them;
- otherwise write `template:: <name>` on the request's block in one `workspace/applyEdit`, replacing a `template::` line the block has or adding the line after its last property line, and write `template-including-parent:: false` the same way when `including_parent` is `false`, as Logseq's `set-block-property!` writes them.

On `exists` the form SHALL stay open, keep the focus in the name field, and the view SHALL show Logseq's warning, "Template already exists!", as an `error` notice that stays until the person closes it, as Logseq shows it with `notification/show!` and the status `:error`. On `landed` the menu SHALL close. A name that holds a line break SHALL make the request a bad request. A line that starts no block SHALL make the answer `stale`.

The item writes a property on a block of a page the view already shows, and decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Make a template of a block without children

- **WHEN** the buffer holds `- first\n- second\n`, and the person right-clicks the bullet of `- second`, chooses Make a Template, types ` Daily ` and clicks Submit
- **THEN** Neovim is asked for one edit and its buffer holds `- first\n- second\n  template:: Daily\n`, and the form showed no switch

#### Scenario: Leave out the parent block

- **WHEN** the block `- meeting` has a child, and the person chooses Make a Template, turns the switch off, types `Meeting` and submits
- **THEN** the block holds `- meeting\n  template:: Meeting\n  template-including-parent:: false` above its child

#### Scenario: A name another template has

- **WHEN** a page of the garden holds a block with `template:: Daily`, and the person submits the name `daily` for another block
- **THEN** the answer is `exists`, no edit is sent, the form stays open, and an error notice says "Template already exists!"

#### Scenario: A blank name

- **WHEN** the person submits a name of only spaces
- **THEN** no request is sent and the form stays open

