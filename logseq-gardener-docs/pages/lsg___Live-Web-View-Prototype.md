tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Plugin-System-Analysis]], [[lsg/Ref/Plugin-Host-API]], [[lsg/How-To/Preview-a-Page-in-a-Browser]], [[lsg/Language-Server]]

- # Live Web View Prototype
	- A web view of the garden can stay in sync with LazyVim as you type, both ways, if it is served by the process that runs `lsg lsp`. A throwaway prototype showed a change in Neovim reaching the browser in a few milliseconds on a journal page, apart from a wait of up to 150 ms that Neovim adds when you type quickly, and an edit in the browser reaching the unsaved Neovim buffer in about 3 ms. The slow parts are elsewhere: `lsg`'s renderer can only draw a page after preparing the whole garden from disk, and a very large page is slow to redraw in the browser when the whole page is sent on each keystroke.
	- This page answers the questions in [Issue #1313 · Explore a live web view that stays in sync with LazyVim](https://github.com/codekiln/logseq-gardener/issues/1313), part of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306), and lists the work that follows. [[lsg/Plugin-System-Analysis]] gives the design the prototype tested.
	- ## What the prototype does
		- Neovim starts the prototype in place of `lsg lsp`, and the prototype starts `lsg lsp` and passes every message through, so completion, hover and the rest work as usual. Because it reads the same messages, it knows the text of each open buffer before you save, as the language server does.
		- After each change it draws the page you are editing and pushes it to the browser with server-sent events, a one-way stream the browser keeps open. Click a block in the browser and the Markdown of its first line appears for editing; press Enter and the prototype asks Neovim to change that line with `workspace/applyEdit`, the language server request that editors use for renames and code actions. The buffer changes and stays unsaved, as if you had typed the edit.
		- The prototype draws bullets, indentation, page links and task markers itself, a small stand-in for `lsg`'s renderer. A separate timing program measures `lsg`'s real renderer and index on the same garden. The code and the steps to run it are in [`experiments/live-web-view`](https://github.com/codekiln/logseq-gardener/tree/main/experiments/live-web-view).
	- ## Can the language server's process also serve the web view?
		- Yes. The process Neovim talks to as its language server already holds every buffer's text, gets each change as you type and can ask Neovim to edit a buffer. A separate process would need its own way to get the unsaved text from Neovim and to send edits back, which is the job the language server protocol already does.
		- The prototype served the browser from its own threads and passed each message to `lsg lsp` before drawing anything, so the language server never waited on the browser. `lsg lsp` would do the same with a thread that answers the browser and a channel into its main loop, as its file watcher does.
		- Each Neovim starts its own `lsg lsp`, so two Neovims on one garden would serve two web views, and a web view lasts as long as the Neovim that started it. The `lsg preview` server that [`\v`]([[lsg/Keymap/Backslash-v]]) starts works the same way today.
		- Neovim answers `applied: true` to an edit that names an older version of the buffer, and then drops the edit without changing the buffer. A live view has to confirm a browser edit by the next change Neovim sends, not by the answer.
	- ## How fast does an edit in Neovim reach the page?
		- The measurements below come from a copy of logseq-encode-garden, which has about 11,500 pages and journals, on 2026-12-29. A headless Neovim, run by a script with no window, added or removed one letter at the end of a line every 250 ms, 30 times on each page; a headless browser recorded when it drew each version. Each row below times one step, from the end of the step before it.
		- | Step | Journal page, 31 lines | Largest page, 1,602 lines |
		  | --- | --- | --- |
		  | Neovim sends the change to the prototype | median 0.4 ms | median 0.4 ms |
		  | The prototype draws the page | median 0.1 ms | median 1.8 ms |
		  | The page travels to the browser | median 0.6 ms | median 8.5 ms |
		  | The browser draws it | median 0.4 ms | median 16 ms |
		  | **From keystroke to drawn page** | **median 1.7 ms, 95th percentile 52 ms** | **median 29 ms, 95th percentile 72 ms** |
		- The slow 95th percentile on both pages comes from Neovim, not the web view. Neovim waits until 150 ms have passed since it last sent a change (`debounce_text_changes`). The first keystroke after opening the page waited the full 150 ms and the second about 50 ms; later keystrokes, 250 ms apart, went at once. Someone typing faster than one key every 150 ms sees each change up to 150 ms late, unless the live view lowers that setting.
		- On the largest page, each keystroke sent the whole page, about 700 KB, and the browser spent most of the time replacing it. Sending only the changed block should bring the largest page close to a journal's time; [Issue #1905 · Serve a live web view from lsg lsp that stays in sync with Neovim](https://github.com/codekiln/logseq-gardener/issues/1905) will measure it.
		- An edit from the browser reached the Neovim buffer in about 3 ms on both pages. The browser drew the result, after Neovim sent the change back, 6 ms after the edit on the journal and 98 ms on the largest page.
		- `lsg`'s own parts, timed on the same garden:
			- | Step | Time |
			  | --- | --- |
			  | Load the index, `lsg lsp`'s in-memory copy of every page and its links, once when `lsg lsp` starts | 2.6 s |
			  | Replace one page's text in the index, on each change `lsg lsp` receives | median 0.15 ms on the journal, 8.6 ms on the largest page |
			  | Prepare the whole site: read every file and work out each page's links and references, which `lsg preview` does after every save before it can show a page | 4.6 s |
			  | Render one page of a prepared site with `lsg`'s real renderer | 0.8 ms on the journal, 3.8 ms on the largest page |
		- `lsg`'s real renderer is fast enough for every keystroke, but at the time of the prototype it rendered only from a site prepared from the files on disk. A live view needs it to render a page from the current text, which includes unsaved buffers, and the fastest path through `lsg preview` was a save, a 4.6 s preparation and the page's once-a-second check for a new version.
		- ### Rendering one page from new text
			- A prepared site can now render one of its pages from new text without preparing the site again, through `PreviewSite::render_text` in the SDK, which [Issue #1904 · Render one page from the index's current text without preparing the whole site](https://github.com/codekiln/logseq-gardener/issues/1904) added. `render_text` returns the page a fresh preparation with that text would serve. When the text changes something other pages depend on, such as the page's title or a link to a page the garden does not have yet, `render_text` returns `PrepareAgain` with the reason, and the garden must be prepared again.
			- Timed on the same garden on 2026-12-29, typing one letter at the end of the page's last line, with the prototype's timing program:
			- | Page | Prepare the site again | Render from the new text |
			  | --- | --- | --- |
			  | Journal page, 31 lines | 5.0 s | median 1.0 ms, 95th percentile 1.3 ms |
			  | Largest page, 1,602 lines | 5.0 s | median 25 ms, 95th percentile 26 ms |
			- Both renders matched a fresh preparation of the edited file. On the large page, the time goes to work that grows with the page: working out its own references, comparing the names it writes, parsing it and drawing it.
	- ## What does the web view need from the host API?
		- The [[lsg/Ref/Plugin-Host-API]] was built for a site that changes only when it is published again, and the live view changes on every keystroke:
			- `onPageAdopted` fires when the reader moves to another page. A plugin in the live view also needs to hear when the page it is on changes, with the blocks that changed and a signal that ends listeners belonging to the old content.
			- The host treats a new `revision` as a rebuilt site and offers to reload. In the live view the revision would change on every keystroke, so the host must tell the live view apart from the published site.
			- A plugin and the host need a stable way to name a block, such as its source line or its `id::`. The prototype marks each block with its first line's number, which the edit request then names.
			- A plugin that changes the page, as Logseq's `logseq.Editor` does, needs to ask the host for an edit and learn whether it landed, which the host knows from Neovim's next change.
	- ## What comes next
		- [Issue #1904 · Render one page from the index's current text without preparing the whole site](https://github.com/codekiln/logseq-gardener/issues/1904) came first, because both the live view and a faster `lsg preview` need it; the section above has its timings.
		- [Issue #1905 · Serve a live web view from lsg lsp that stays in sync with Neovim](https://github.com/codekiln/logseq-gardener/issues/1905) builds the view inside `lsg lsp`, sends only changed blocks and confirms browser edits by Neovim's next change. It shipped; [[lsg/How-To/See-a-Page-Live-in-a-Browser]] shows how to use it. On a copy of logseq-encode-garden, a keystroke in a journal page reached the browser in about 3 ms. On the garden's largest page, a single block of about 1,600 lines, it took 36 ms at the median and 75 ms at the 95th percentile, most of it in rendering the page again.
		- [Issue #1906 · Add live page events and edits to the Plugin Host API](https://github.com/codekiln/logseq-gardener/issues/1906) adds what a site plugin needs to work in the live view.
