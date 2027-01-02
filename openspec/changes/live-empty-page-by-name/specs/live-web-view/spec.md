## MODIFIED Requirements

### Requirement: Go to the next, previous or tomorrow's journal with Logseq's keys

In the live view, outside every text field and with no Control, Alt or Command key, `g` then `n` within a second SHALL open the journal of the day after the journal on screen, `g` then `p` the journal of the day before, and `g` then `t` tomorrow's journal, as Logseq 0.10.15's `go-to-next-journal!`, `go-to-prev-journal!` and `go-to-tomorrow!` do ([journal.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L15-L37), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L460-L467)). On a page that is not a journal, `g n` and `g p` SHALL count from today.

- The browser SHALL post the key to `POST /_lsg/live/journal` with the route it shows and the token in the request header that edits use. A request without the token SHALL be refused with 403.
- `lsg lsp` SHALL work out the day as `lsg.openJournal` does for `next`, `previous` and `tomorrow`, and SHALL answer with the journal's route. While following is on, it SHALL also ask the Neovim that leads the view to open that journal as `lsg.openJournal` opens it: with `window/showDocument`, and with the journal template written into the buffer of a new journal of today or a later day. With following off, Neovim SHALL be asked nothing.
- The browser SHALL load the answered route, as a click on a link loads a page, so Back returns to the page before.
- A journal with no file SHALL open too. When no page names it, the view SHALL draw it as an empty page, as the requirement `An empty page for a name no page has` says. When a page names it, the view SHALL open the page that name makes.
- In a garden whose `logseq/config.edn` sets `:feature/enable-journals? false`, the keys SHALL do nothing, the route SHALL answer no journal, and Neovim SHALL be asked nothing.
- The view's palette, `Mod+Shift+P`, SHALL list `Go to next journal`, `Go to previous journal` and `Go to tomorrow` with their keys, outside the block editor, and the site search's commands SHALL list them beside `Go to journals`, while journals are on. On the published site the keys SHALL do nothing and SHALL NOT be listed, as it publishes only journals with a file.

The journal on screen is the page the route shows, by these cases:

- a journal with a file, and a journal with no file that a link names: its date;
- a page with a file, a page only links, tags or a property value name, a namespace parent with no file, and the pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`: no journal, so today;
- an alias: the browser shows the page the alias names, so that page decides;
- a page hidden by `public:: false` or by `:hidden`: the view shows no such page, so the case doesn't apply;
- a name in a different letter case: the route names one page whatever the case of the link that led there, so the case doesn't apply.

#### Scenario: The next day's journal

- **WHEN** the browser shows the journal of 2026-12-30, whose file exists, and the person presses `g` then `n`
- **THEN** the browser opens the journal of 2026-12-31, and with following on, Neovim opens `journals/2026_12_31.md`

#### Scenario: The day before

- **WHEN** the browser shows the journal of 2026-12-30 and the person presses `g` then `p`
- **THEN** the browser opens the journal of 2026-12-29

#### Scenario: Tomorrow

- **WHEN** today is 2027-01-01 and the person presses `g` then `t` on any page
- **THEN** the browser opens the journal of 2027-01-02, and with following on, Neovim opens `journals/2027_01_02.md` with the journal template written into its buffer, unsaved

#### Scenario: A journal with no file

- **WHEN** no file or link gives the journal of 2026-12-31 and the person presses `g` then `n` on the journal of 2026-12-30
- **THEN** the browser shows the page `Dec 31st, 2026` with one empty block, no file is written, and after the person saves the journal in Neovim, the browser shows the saved page at the same address

#### Scenario: A page that is no journal

- **WHEN** today is 2027-01-01, the browser shows `pages/Fruit.md` and the person presses `g` then `p`
- **THEN** the browser opens the journal of 2026-12-31

#### Scenario: Following off

- **WHEN** following is off and the person presses `g` then `n`
- **THEN** the browser opens the next journal and Neovim is asked nothing

#### Scenario: Journals turned off

- **WHEN** the garden sets `:feature/enable-journals? false` and the person presses `g` then `n`
- **THEN** the browser stays on its page, Neovim is asked nothing, and neither the palette nor the site search lists a journal command

#### Scenario: In the block editor

- **WHEN** the person types `g` then `n` in the block editor
- **THEN** the text holds `gn` and no journal opens

## ADDED Requirements

### Requirement: An empty page for a name no page has

When a journal key, a plugin's `host.openPage` or a plugin's `host.createPage` goes to a name that no file or name gives a page, the live view SHALL draw an empty page, as Logseq 0.10.15's page view adds the page to its database with no file and shows it with one empty block and the hint "Click here to edit..." ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L113-L148), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)).

- The page SHALL show the title as given and one empty block with that hint. A journal title in the garden's format SHALL draw a journal page.
- The page SHALL be at the route publishing gives the title, so the page the file makes once saved takes the same address. The same name in another letter case SHALL go to the same page. When another page holds that route, no empty page SHALL be drawn.
- The page SHALL stay until a preparation gives its route or its file a page, as the save of its file does; a preparation for another file's save SHALL keep it. The same name in another letter case SHALL make its file the one that call opens.
- The page's file SHALL be the file a link to the name opens. While a Neovim buffer holds that file and the buffer is empty, the empty block SHALL be the buffer's first line: typing in it SHALL write the buffer, as typing in a block of any page does, and Logseq writes the page's file. Once the buffer holds text, the page SHALL keep its drawing without the hint and say that the text shows after the save, because the garden has no page to draw the text on until the file exists. While no buffer holds the file, the block SHALL take no edit.
- A visit to the page, such as the one `host.openPage` makes, SHALL open its file in Neovim while following is on, as a visit to a journal with no file does.

The page cases of Logseq parity:

- a page with a file, a page only a link, a tag or a property value names, an alias, and a namespace parent with no file: a page the live view already draws, so no empty page is drawn;
- a journal with a file, or one a link names: its page, so no empty page; a journal with neither: an empty journal page;
- a name in a different letter case from a page's title: finds that page; a name no page has, in any case: the one empty page;
- a page hidden by `public:: false`: drawn by the live view as any page; a page hidden by `:hidden`: Logseq doesn't read it, so its name gets an empty page, unless the file is at the path a link to the name opens, where the name finds nothing;
- a property key's page: drawn by the live view; a page Logseq creates in every graph, such as `TODO`, that nothing names: an empty page titled as Logseq spells it.

#### Scenario: A name no page has

- **WHEN** a plugin calls `host.openPage("Quince")` and no file, link, tag or property names `Quince`
- **THEN** the browser shows the page `Quince` with one empty block that reads "Click here to edit...", and no file is written

#### Scenario: Typing in the empty block

- **WHEN** the browser shows the empty page `Quince`, Neovim holds an empty buffer for `pages/Quince.md`, and the person types `ripe` in the empty block
- **THEN** the buffer holds `- ripe`, and the page says the text shows after the save

#### Scenario: The saved file takes the address

- **WHEN** the person saves `pages/Quince.md` in Neovim
- **THEN** the browser shows the saved page `Quince` at the empty page's address

#### Scenario: Another letter case

- **WHEN** a plugin calls `host.openPage("quince")` after `host.openPage("Quince")` drew an empty page
- **THEN** the browser goes to the same page

#### Scenario: No buffer holds the file

- **WHEN** the browser shows the empty page `Quince` before Neovim holds `pages/Quince.md`
- **THEN** the empty block takes no edit, and no file is written
