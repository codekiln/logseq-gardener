## ADDED Requirements

### Requirement: Open the clicked page in Neovim

When the person clicks a link in a page of the live view to another page the view serves, with the main mouse button and no modifier key, the browser SHALL tell the view the link's route with `POST /_lsg/live/visit`, which carries the view's token, and SHALL then load the page itself as any link loads, so the browser's Back button returns to the page before. A link to one of the view's own files under `/_lsg/`, a link to another site and a link with a `target` SHALL send nothing.

On a visit, when the route is a page the view publishes and following is on for the editor that last sent `lsg.liveView`, `lsg lsp` SHALL ask that editor to show the page's file with `window/showDocument`, taking the focus. A page whose file exists SHALL open that file. A page with no file, such as a namespace parent or a page only references name, SHALL open the file Logseq would create for its title, as `gd` opens it, and `lsg lsp` SHALL NOT write the file. The page's name is already a link in the garden, so a visit SHALL NOT ask for a URL-safe name, as `lsg.openPage` asks for a new name where `:lsg/url-safe-page-names` is on. The home page's route SHALL open the page `:default-home` names, when it names one. A visit SHALL ask nothing when the view does not run, when following is off, when the route is a list such as All pages or the graph, or when the editor did not announce `window.showDocument.support`.

Following SHALL be on when `lsg.liveView` starts leading, unless its optional second argument is an object whose `follow` is `false`. `lsg.liveFollow` SHALL turn following on, with a URI or with no arguments, which the plugin sends when its switch comes on in a buffer that is no page, and `lsg.liveCursor` with no arguments SHALL turn it off. The Neovim plugin SHALL send `live_follow` as `follow` with `lsg.liveView`, and `lsg.liveFollow` with no arguments when the `lsg_live_follow` switch comes on, so with `<leader>uV` off a click moves only the browser.

Once Neovim has the page open, the browser SHALL show the page drawn from its buffer, so the person can edit its blocks from the browser, as for any page open in an editor. The browser SHALL NOT follow Neovim back to the page it is leaving while it loads the clicked page.

This decides no page that `lsg` knows: the route is one the view already serves, and the file is the one `gd` opens for the page's title, so the page cases of Logseq parity follow the requirement `Serve a garden's pages as publishing renders them` in the live-page-preview specification and the definition capability. Logseq 0.10.15 has no editor outside its own window; a click on a link there opens the page for editing, which this matches.

#### Scenario: A click on a page with a file

- **WHEN** the editor that opened the view has following on and the browser posts a visit to the route of `pages/Pear.md`
- **THEN** `lsg lsp` sends that editor `window/showDocument` for `pages/Pear.md` with `takeFocus` true

#### Scenario: A click on a page without a file

- **WHEN** the browser posts a visit to the route of the namespace parent `Plants` of `pages/Plants___Fern.md`, which no file holds
- **THEN** `lsg lsp` sends `window/showDocument` for the file Logseq would create for `Plants`
- **AND** no file is written

#### Scenario: Following is off

- **WHEN** the editor opened the view with `follow` set to `false`, or turned following off with `lsg.liveCursor` with no arguments, and the browser posts a visit
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: Another Neovim opened the view since

- **WHEN** two Neovims share the server, the second opened the view last, and the browser posts a visit
- **THEN** only the second Neovim receives `window/showDocument`

#### Scenario: A route that is no page

- **WHEN** the browser posts a visit to a route the view does not serve as a page, such as the graph
- **THEN** `lsg lsp` sends no `window/showDocument`

#### Scenario: Another site posts a visit

- **WHEN** a request to `/_lsg/live/visit` carries no token or the wrong one
- **THEN** the view answers 403 and Neovim opens nothing

#### Scenario: Editing the clicked page from the browser

- **WHEN** Neovim opens the clicked page in a buffer
- **THEN** the browser receives an update with the buffer's version and the page's source, and a click on a block opens the block editor
