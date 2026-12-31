## ADDED Requirements

### Requirement: Follow the page Neovim shows

`lsg lsp` SHALL answer the `workspace/executeCommand` command `lsg.liveFollow`, whose one argument is the URI of a document, with `null`. When the live view runs, the editor that sent the command is the one that last sent `lsg.liveView`, and the document is a page the view publishes, the view SHALL send each browser that shows another page of the view an update that names the document's page route as `follow`. The browser SHALL then open that route, as a click on a link opens it, unless the person is editing a block in it. The command SHALL change nothing when the view does not run, when another editor sent `lsg.liveView` since, or when the document is not a page the view publishes, such as a file outside the garden; the browser stays where it is.

The Neovim plugin SHALL send `lsg.liveFollow` with the buffer's URI each time the person enters a buffer that `lsg lsp` is attached to, after this Neovim has opened the live view with `:Lsg live`, while the `setup()` option `live_follow` is on. `live_follow` SHALL be on by default. The plugin SHALL offer the switch as a `Snacks.toggle` with the id `lsg_live_follow`, named "Live View Follows Neovim", on the buffer-local key `<leader>uV`, set from the `keys.toggle_live_follow` option, which `false` turns off. Turning the switch on SHALL send the current buffer at once. A buffer with no `lsg lsp`, such as a terminal or the file explorer, SHALL send nothing.

This decides no page that `lsg` knows: the browser opens the route `lsg preview` gives the file, so the page cases of Logseq parity follow the requirement `Serve a garden's pages as publishing renders them` in the live-page-preview specification. Logseq 0.10.15 has no editor outside its own window; its main view always shows the page being edited, which following matches.

#### Scenario: Following a link in Neovim

- **WHEN** the browser shows the live view of `pages/Fruit.md` and the person follows a link to `pages/Pear.md` with `gd`
- **THEN** the browser shows the page of `pages/Pear.md` without `\V`

#### Scenario: The server sends the route

- **WHEN** a browser subscribes to the page of `pages/Fruit.md` and the editor that opened the view sends `lsg.liveFollow` with the URI of `pages/Pear.md`
- **THEN** the browser receives an update whose `follow` is the route of `pages/Pear.md`

#### Scenario: A buffer outside the garden

- **WHEN** the editor sends `lsg.liveFollow` with the URI of a file outside the garden
- **THEN** no browser receives a `follow` update

#### Scenario: The browser follows the Neovim that opened it

- **WHEN** two Neovims share the server, the first opened the view, and the second sends `lsg.liveFollow`
- **THEN** no browser receives a `follow` update

#### Scenario: The last Neovim to press `\V` leads

- **WHEN** the second Neovim then opens the view with `lsg.liveView` and sends `lsg.liveFollow` with the URI of `pages/Pear.md`
- **THEN** the browser receives an update whose `follow` is the route of `pages/Pear.md`

#### Scenario: Following turned off

- **WHEN** the person turns off `lsg_live_follow` with `<leader>uV` and switches to another page
- **THEN** Neovim sends no `lsg.liveFollow` and the browser stays on its page

#### Scenario: A terminal buffer

- **WHEN** the person switches from a page to a terminal buffer
- **THEN** Neovim sends no `lsg.liveFollow` and the browser stays on its page
