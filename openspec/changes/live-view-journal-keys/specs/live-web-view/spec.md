## ADDED Requirements

### Requirement: Go to the next, previous or tomorrow's journal with Logseq's keys

In the live view, outside every text field and with no Control, Alt or Command key, `g` then `n` within a second SHALL open the journal of the day after the journal on screen, `g` then `p` the journal of the day before, and `g` then `t` tomorrow's journal, as Logseq 0.10.15's `go-to-next-journal!`, `go-to-prev-journal!` and `go-to-tomorrow!` do ([journal.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/journal.cljs#L15-L37), [config.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L460-L467)). On a page that is not a journal, `g n` and `g p` SHALL count from today.

- The browser SHALL post the key to `POST /_lsg/live/journal` with the route it shows and the token in the request header that edits use. A request without the token SHALL be refused with 403.
- `lsg lsp` SHALL work out the day as `lsg.openJournal` does for `next`, `previous` and `tomorrow`, and SHALL answer with the journal's route. While following is on, it SHALL also ask the Neovim that leads the view to open that journal as `lsg.openJournal` opens it: with `window/showDocument`, and with the journal template written into the buffer of a new journal of today or a later day. With following off, Neovim SHALL be asked nothing.
- The browser SHALL load the answered route, as a click on a link loads a page, so Back returns to the page before.
- A journal with no file SHALL open too. When no page names it, the view SHALL draw it as a journal page with its title and no blocks, at the route publishing gives the journal's title, until a preparation gives that route a page, as the save of the journal's file does; a preparation for another file's save SHALL keep the empty page. When a page names it, the view SHALL open the page that name makes.
- In a garden whose `logseq/config.edn` sets `:feature/enable-journals? false`, the keys SHALL do nothing, the route SHALL answer no journal, and Neovim SHALL be asked nothing.
- The view's palette, `Mod+Shift+P`, SHALL list `Go to next journal`, `Go to previous journal` and `Go to tomorrow` with their keys, outside the block editor, and the right sidebar's Help card and the site search's commands SHALL list them beside `Go to journals`, while journals are on. On the published site the keys SHALL do nothing and SHALL NOT be listed, as it publishes only journals with a file.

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
- **THEN** the browser shows the page `Dec 31st, 2026` with no blocks, no file is written, and after the person saves the journal in Neovim, the browser shows the saved page at the same address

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
