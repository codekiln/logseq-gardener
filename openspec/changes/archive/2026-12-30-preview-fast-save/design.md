## Context

`lsg preview` (`src/preview.rs`) prepares the garden with `preview_site`, answers requests from inside that call's closure until a file changes, and then returns and prepares again. Each preparation borrows from the stack frame of `build_site`, so one thread can hold only one prepared site, and nothing is served from a new state until the whole preparation is done.

Timed on a copy of logseq-encode-garden on 2026-12-29: a preparation took 5.1 s (read 1.0 s, parse 0.6 s, index 3.1 s, render 0.1–0.4 s). On macOS the watcher is `notify`'s polling watcher with a 1 s interval, because `notify`'s FSEvents backend pulls in packages without license text and its kqueue backend needs one file descriptor per file ([lsp-server-start design](../archive/2026-11-15-lsp-server-start/design.md)). One poll of the encode garden costs about 60 ms of CPU. The page's reload script checks `/_lsg/revision` once a second. A save therefore reaches the browser 5 to 7 seconds later.

`PreviewSite::render_text` renders one page of a prepared site from new text, returning the bytes a fresh preparation with that text would serve, or `PrepareAgain` with the reason when the text changes something other pages depend on. The live view in `lsg lsp` (`crates/logseq-gardener-lsp/src/features/live/site.rs`) already uses it for unsaved buffers.

## Goals / Non-Goals

**Goals:**

- A save of a page whose change `render_text` accepts reaches the open browser page well under a second after the file is written, from Neovim and from other programs.
- Every page the preview serves equals the page `lsg publish` writes once the background preparation finishes.
- A page does not reload a second time when the background preparation produces the same bytes.

**Non-Goals:**

- Making the publisher's indexes update one file at a time. That is the larger change the issue proposes; this design gets the result the issue asks for without it, and the full preparation stays the source of truth. A follow-up can still make the preparation itself faster.
- Changing the SDK or `render_text`'s rules.
- Changing the macOS watcher backend or its interval.

## Decisions

### Render the changed page first, then prepare in the background

After the quiet period, the preview calls `render_text` for each changed Markdown file that the newest prepared site has a route for. When every changed file renders, it keeps the rendered bytes by route, consulted before the prepared site, and puts them in the cache in place of the old page, so the browser gets the new page in a millisecond. The fast render does not count a revision: `/_lsg/revision` still counts preparations, and the page's tag tells the browser to reload. A preparation started after a fast render reads the saved text, so when it finishes, the preview drops the pages rendered before it started and keeps those rendered while it ran, until the next preparation. Either way it starts a full preparation.

The page is exactly the page a fresh preparation would serve, by `render_text`'s contract. Other pages that the change touches, such as the linked references of a page a new link points to, are stale until the background preparation finishes, a few seconds later. This follows [Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md): the person looks at the page they saved, and that page is right at once.

Alternative: incremental indexes in the SDK, as the issue proposed. The index phase alone builds references, queries, search, hierarchy and flashcards across about 1,200 lines of `build_site`; making each update per file is weeks of work with many ways to diverge from `lsg publish`. The fast render reuses the code path that already guarantees equality.

### Run each preparation on its own thread

Each preparation runs `preview_site` on a new thread. When its closure gets the prepared site, it tells the main thread, then answers the requests the main thread forwards to it until the main thread retires it. The main thread holds the event channel, forwards each request to the newest finished preparation, renders changed pages through it, and starts at most one preparation at a time, starting one more afterwards when a change came meanwhile. A retired thread answers what is already in its channel, then returns, which frees its site.

This keeps a second save during a preparation fast, which matters because a person who saves often saves again within 5 seconds. Two prepared sites are in memory for a few seconds; the SDK's shared caches (`code::HIGHLIGHTED`, the accent table) are already behind locks or read-only.

Alternative: keep one thread and block during the preparation. Simpler, but a save during the 5-second preparation waits for it, then for another full preparation.

### Reload a page when its own bytes change

Each served HTML page carries a tag, a hash of the page's bytes before the reload script goes in. The reload script asks `/_lsg/revision?route=ROUTE&seen=TAG` and reloads when the answer differs. The connection thread answers at once when the bytes now served at the route have another tag; otherwise it waits on a condition variable that each new revision wakes, up to 25 seconds, and the script asks again. `/_lsg/revision` with no query keeps answering the revision count, which the tests and older pages use.

The bytes at the route come from the cache, or from the newest preparation through the main thread, so a request made during a preparation waits for nothing more than the page it names. A page whose bytes are the same in the new preparation keeps its tag and does not reload; a page the change touched elsewhere reloads by itself.

Alternative: keep one global revision. Each save would reload the page twice, once for the fast render and once for the background preparation, and would reload every open tab.

### Take changed paths from standard input

The watcher also sends the paths it saw, so the preview knows which files to render. On macOS the polling watcher notices a change up to 1 s late; a shorter interval would cost about a quarter of a core on the encode garden. Instead `lsg preview` reads lines from its standard input, each a path, and Neovim's `:Lsg preview` starts the server with a standard-input pipe and writes each written buffer's path to it from a `BufWritePost` autocommand. A path from standard input is rendered at once, without the 150 ms quiet period, since the editor has finished writing. The watcher then reports the same save; a file whose text matches the text last reported is no change, so the save renders and prepares once. A save from another program still arrives through the watcher. End of input stops the reader and nothing else, so a person who runs `lsg preview` in a terminal is not affected.

Alternative: an HTTP request from Neovim, such as `/_lsg/changed?file=`. It needs `curl` or a socket client in Lua; the pipe is already there with `vim.system`.

## Risks / Trade-offs

- [Other pages are stale for a few seconds after a fast render] → The background preparation always follows and their tags change, so each open page that changed reloads by itself.
- [Two preparations' memory at once] → Only while one runs; the old site is dropped as soon as the new one takes over.
- [Fast render and preparation disagree] → `render_text`'s tests compare it with a fresh preparation; `tests/preview.rs` checks the page after the background preparation equals the published page, and a disagreement shows as one extra reload, not a wrong page.
- [A path on standard input that is outside the garden or not a page] → A path outside the garden, outside the folders the watcher watches, or one the watcher ignores, such as a swap file, is dropped. Any other path counts as a change and starts a preparation, as a watcher event does; `render_text` is only called for paths the prepared site has a route for.
- [A preparation fails, and the watcher then reports the same save] → The second report has the same text and changes nothing, so the preview keeps serving the newest finished preparation until the next real change. A preparation fails only on an error the person must fix in the garden, which is itself a change.
- [A preparation's thread stops without finishing, such as after a panic] → A guard reports it to the main thread as a failure: before the first preparation the preview exits with the error, and afterwards it keeps serving and prepares again on the next change. When the newest preparation's thread stops answering, the preview prepares again.
- [Each open tab holds a waiting reload request, and a browser opens only a few connections to one address] → A hidden tab stops asking until it is shown again, so only the tabs a person can see hold a connection.
