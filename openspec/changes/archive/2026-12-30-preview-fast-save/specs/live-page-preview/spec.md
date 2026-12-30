## MODIFIED Requirements

### Requirement: Follow changes on disk

The preview SHALL watch `pages/`, `journals/` and `assets/` and their subfolders and `logseq/config.edn`, and the garden root and each other folder that holds a Markdown file `garden::outside_note_files` lists, without their subfolders, ignoring hidden files and folders and Logseq's `bak` folder. It SHALL also read its standard input, one path per line, absolute or relative to the garden root, and treat each line as a change to that file.

After a change, once no further change has come for 150 ms, the preview SHALL render each changed Markdown file that is a page of the newest finished preparation from the file's new text with `PreviewSite::render_text`, and when every changed file renders, it SHALL serve those pages in place of the prepared ones until a preparation that read the new text finishes. A save that an editor names on standard input SHALL be rendered at once, without the 150 ms wait, when the path is in a folder the preview watches; any other path SHALL be ignored. A file with the same text it had at its last reported change SHALL count as no change, so a save the editor and the watcher both report renders and prepares once. Whether or not that render succeeds, it SHALL then prepare the garden again on another thread, and SHALL answer every request from the newest finished preparation until the new one finishes; it SHALL then empty its cache, count a new revision and answer from the new preparation. A change that comes while a preparation runs SHALL be rendered against the newest finished preparation in the same way, and SHALL start one more preparation once the running one finishes. `GET /_lsg/revision` SHALL answer the number of preparations.

Each HTML page the preview serves SHALL carry a tag that names its bytes. `GET /_lsg/revision?route=ROUTE&seen=TAG` SHALL answer the tag of the bytes the preview now serves at ROUTE, or `-` when it serves none, as soon as that differs from TAG, and otherwise once 25 seconds have passed. A served page's reload script SHALL wait on that request and reload the page when the answer differs from the page's own tag, so a page reloads when its own bytes change and not when another page's do.

This requirement decides when a page is served again, not which pages the preview serves, so the page cases in Logseq parity do not apply.

#### Scenario: A change to the open page

- **WHEN** a client has opened `/Pear/`, and another program writes `- A ripe pear.` to `pages/Pear.md`
- **THEN** `/_lsg/revision` changes, and `/Pear/` then shows `A ripe pear.`

#### Scenario: A change the prepared site renders alone

- **WHEN** a client has opened `/Pear/`, and another program adds a block of plain text to `pages/Pear.md`
- **THEN** stderr says the preview rendered `pages/Pear.md` from its new text, and `/Pear/` shows the block before the next preparation finishes

#### Scenario: The page after the background preparation

- **WHEN** a change to `pages/Pear.md` was rendered from its new text, and the background preparation then finishes
- **THEN** `/Pear/` answers the bytes `lsg publish` writes for the changed file, and its tag is the tag it had after the fast render

#### Scenario: The reload request answers a changed page

- **WHEN** a client waits on `/_lsg/revision?route=Pear/&seen=TAG` with the tag of the `/Pear/` it was served, and another program then changes `pages/Pear.md`
- **THEN** the request answers a tag other than TAG

#### Scenario: A change to another page leaves the page's tag alone

- **WHEN** a client has opened `/Pear/`, and another program changes `pages/Plum.md`, which neither links to nor is linked from `Pear`
- **THEN** the tag `/_lsg/revision?route=Pear/` answers after the next preparation is the tag `/Pear/` had before

#### Scenario: A path on standard input

- **WHEN** a client has opened `/Pear/`, `pages/Pear.md` changes, and its path is written to the preview's standard input
- **THEN** `/Pear/` shows the change without waiting for the watcher

#### Scenario: A change to a README at the root

- **WHEN** the garden holds `README.md` at its root, and another program changes it
- **THEN** `/_lsg/revision` changes

### Requirement: Open the current page from Neovim

`:Lsg preview` SHALL start `lsg preview --graph ROOT` for the current buffer's Logseq graph root, with the plugin's `cmd` option's program, the first time it runs for that graph in this Neovim, and SHALL open `ADDRESS_lsg/open?file=FILE` for the buffer's file with `vim.ui.open` once the server prints its address. Later runs for the same graph SHALL use the same server. While a server runs, Neovim SHALL write the full path of each buffer it writes inside that server's graph root, followed by a newline, to the server's standard input. Neovim SHALL stop every server it started when it exits. In a buffer outside a Logseq graph it SHALL warn and start nothing. When the buffer has unsaved changes it SHALL say that the preview shows the file on disk.

#### Scenario: Preview a page

- **WHEN** `:Lsg preview` runs in `pages/Recipes.md` of the fixture Logseq graph
- **THEN** `vim.ui.open` receives an address on `127.0.0.1` that ends in the file's path, and that address leads to `/Recipes/`, which holds `<h1>Recipes</h1>`

#### Scenario: Write a previewed page

- **WHEN** a preview server runs for the fixture Logseq graph, and `:write` runs in `pages/Recipes.md`
- **THEN** the server's standard input receives the full path of `pages/Recipes.md` and a newline
