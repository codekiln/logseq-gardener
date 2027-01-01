# Lessons from building and trying lsg

Each entry records what an agent ran into while building or trying `lsg`, newest first. Add yours at the top, in the pull request you are on, with the headings below. `mise run try:doctor` prints the latest entries.

## 2026-12-30 parity:pages on a new test garden stopped with "graph data is not tagged"

- **Symptom:** `mise run parity:pages --garden <test garden>` stopped with `logseq_db.FormatError: graph data is not tagged '~#datascript/DB'`, and the export's `index.html` held an empty `window.logseq_db`.
- **Cause:** The test garden's `logseq/config.edn` didn't set `:publishing/all-pages-public? true`, and no page had `public:: true`, so Logseq's export left out every page.
- **Paved way:** Give a test garden for the parity tasks `{:meta/version 1 :publishing/all-pages-public? true}` in `logseq/config.edn`.
- **Link:** [Issue #2110 · The parity export titles pages/contents.md as contents, not Contents as the app does](https://github.com/codekiln/logseq-gardener/issues/2110)

## 2026-12-30 mise run in a worktree ran the main checkout's copy of a task

- **Symptom:** In a worktree, `mise run search:browser-test` ran `~/ghq/github.com/codekiln/logseq-gardener/.mise/tasks/search/browser-test`, the main checkout's older copy, and failed with the bug the worktree had fixed. `mise tasks ls` listed both `search:browser-test` and `search:browser-test.py`.
- **Cause:** Worktrees live in `.worktrees/` inside the main checkout, and mise reads every `mise.toml` above the folder it runs in. It loaded the main checkout's `.mise/tasks/` beside the worktree's, and when a file's name differed between the two, such as `browser-test` and `browser-test.py`, the main checkout's copy kept the short name. The main checkout's `target/release` also went on PATH, after the worktree's. `ceiling_paths` in a `mise.toml` doesn't stop this, because mise reads it after it has found the files; only the `MISE_CEILING_PATHS` environment variable does.
- **Paved way:** `mise.toml` now turns off its own tasks and its `target/release` entry when mise runs from a worktree under it, so a worktree runs its own tasks with no setup once the main checkout has pulled that `mise.toml`. `mise run try:doctor` warns when a task or a PATH entry still comes from outside the worktree. Until the warning is gone, run the task file under `.mise/tasks/` directly, or set `MISE_CEILING_PATHS` to the `.worktrees` folder.
- **Link:** [Issue #2014 · A mise task run in a worktree can run the main checkout's copy of the task](https://github.com/codekiln/logseq-gardener/issues/2014)

## 2026-12-30 A test in lsp:nvim-check that failed some of the time passed every time alone

- **Symptom:** `mise run lsp:nvim-check` failed in a different test on each run on macOS, such as `block_gaps` with `E490: No fold found`, while CI passed. Run on its own, `block_gaps` passed dozens of times in a row.
- **Cause:** A test that waits for one answer from `lsg lsp`, such as an embed's lines, and then uses another, such as the folding ranges, passes only while the second answer arrives first. That happens on an idle Mac and stops happening when the Mac is busy, as it is during a full check with other agents at work. A second cause failed every time on macOS only: Neovim names a buffer by the real path, `/private/var/folders/…`, while `stdpath("data")` under `$TMPDIR` says `/var/folders/…`, so comparing the two paths as text said they differ.
- **Paved way:** To find a race, run each test on its own several times at once, with a few `yes > /dev/null` processes keeping the CPU busy, and stop those processes afterwards with `pkill -x yes`. A test that fails only then is missing a wait: wait with `vim.wait` on the state the next step needs, such as `vim.fn.foldlevel(lnum) > 0` before `zc`, never on a fixed delay. To compare file paths in the plugin, resolve both with `vim.uv.fs_realpath` first.
- **Link:** [Issue #1995 · Make lsp:nvim-check pass every time on macOS](https://github.com/codekiln/logseq-gardener/issues/1995)

## 2026-12-29 mpv with no audio output refused a test recording, and a long socket path refused every connection

- **Symptom:** A headless test of `podcast-episode` started mpv with `--ao=null` on a small silent WAV, and mpv exited with `Errors when loading file`. Earlier, with the socket in the session's scratch folder, every connection to mpv's IPC socket was refused.
- **Cause:** mpv's null audio output failed to start at the WAV's rate of 1000 samples a second (`[ao/null] Device buffer size not set`). The scratch folder's path made the socket's path longer than a Unix socket allows, so mpv could not create it.
- **Paved way:** For a silent mpv in a test, pass `--no-config --ao=null --audio-samplerate=44100`, as `tests/nvim/podcast_episode.lua` does. Keep a socket's path short: `M.socket()` in `lua/lsg/plugins/podcast_episode.lua` uses `stdpath("run")` and switches to `/tmp` when the path passes 100 characters. Check a path's length before you blame the program.
- **Link:** [Issue #1959 · Play a podcast episode from the timestamp under the cursor in Neovim](https://github.com/codekiln/logseq-gardener/issues/1959)

## 2026-12-29 A bare Neovim in a test wrote its swap file to the real state folder

- **Symptom:** A second run of a small Neovim test in a private tmux server typed into the wrong place. The keys `o### [[AI/` opened the page read-only and appended `I/` to its first line, and the status line showed `[RO]`.
- **Cause:** The test ran `nvim -n -u <config>` without setting the `XDG_*` folders, and the config opened the page itself. That run still wrote a swap file to `~/.local/state/nvim/swap`, the folder of the person's own Neovim. On the next run Neovim found the swap file and stopped at its ATTENTION prompt, and the typed `o` answered it with Open Read-Only. `-n` didn't keep the swap file out of the real folder, and the leftover file was waiting for the person's own Neovim too.
- **Paved way:** Use `mise run nvim:try`, which keeps its folders inside the worktree. For a smaller Neovim test that can't use it, point every `XDG_*` folder at the sandbox under `~/.cache`, keep `MISE_DATA_DIR` and `MISE_CACHE_DIR` on the real folders, and pass the page on the command line, not from the config. If a test already wrote to the real swap folder, delete only the swap files of the sandbox's own page.
- **Link:** [Issue #1638 · Find why typed letters never appeared and the cursor jumped to the first screen row in the [[ menu](https://github.com/codekiln/logseq-gardener/issues/1638)

## 2026-12-29 A headless test that entered insert mode with nvim_feedkeys never returned

- **Symptom:** A `tests/nvim/` script called `vim.api.nvim_feedkeys("i", "nx!", false)` to stay in insert mode, and `mise run lsp:nvim-check` hung until `timeout` killed Neovim.
- **Cause:** With `x!`, `nvim_feedkeys` runs the keys and then waits in insert mode for more keys, which a headless Neovim never gets. A try in LazyVim also showed that `<C-o>` from insert mode returns to insert mode with no `InsertEnter`, so a watch started by `InsertEnter` stopped for the rest of the insert.
- **Paved way:** Type keys with `vim.api.nvim_input` and run the steps in a coroutine that waits on `vim.defer_fn`, as `tests/nvim/stall.lua` and `tests/nvim/block_completion.lua` do. To follow insert mode, use `ModeChanged` and read `vim.v.event.new_mode`.
- **Link:** [Issue #1638 · Find why typed letters never appeared and the cursor jumped to the first screen row in the [[ menu](https://github.com/codekiln/logseq-gardener/issues/1638)

## 2026-12-28 A parity log written under target/ waited hours for a person

- **Symptom:** The worker on Issue #1675 ran a parity baseline that wrote `target/parity-before.log` and `target/parity-export/`, then sat at a permission prompt for hours.
- **Cause:** `target/` in a worktree is a symlink into Mr Boxington's shared build cache under `~/Library/Caches`, outside the folders the harness allows. Cargo writes there without asking, but a write the agent types itself asks a person. The repository's own parity, docs-site and LazyVim tasks also kept their output under `target/`, which taught agents to put their files beside it.
- **Paved way:** Write logs, exports and scratch files in `.try/`, a plain folder in the worktree that Git ignores; the repository's tasks now write there too. Before a write you are unsure of, run `mise run try:doctor <path>`: it says whether the path resolves outside the worktree, and it warns about every top-level link that leads outside.
- **Link:** [Issue #1722 · Workers stop on a permission prompt when they write under target/, a symlink outside the worktree](https://github.com/codekiln/logseq-gardener/issues/1722)

## 2026-12-28 An nvim:try --lua script that waited on timers passed without running

- **Symptom:** `mise run nvim:try --garden <path> --lua check.lua` exited 0 and printed nothing. The script typed into a page with `vim.defer_fn` and checked blink.cmp's menu later, as `tests/nvim/completion_order.lua` does.
- **Cause:** The task runs the script with `-c "lua dofile(…)"` followed by `-c "qa!"`. Neovim quits as soon as the script returns, before any timer fires, and exits 0, so the check never ran.
- **Paved way:** Make a `--lua` script finish its work before it returns: wait with `vim.wait(timeout, condition)`, which runs timers and language-server replies while it waits, and fail with `assert` or `error`, which the task turns into exit 1. Ask the server through `client:request_sync` rather than reading the completion menu. Print what you checked to stderr, so a pass shows evidence.
- **Link:** [PR #1674 · fix(lsp): spell a page without a file as Logseq keeps it](https://github.com/codekiln/logseq-gardener/pull/1674)

## 2026-12-28 Typing in LazyVim lagged on a large graph while lsg lsp answered in a few milliseconds

- **Symptom:** On logseq-encode-garden, completion after `[[AI/` reached Neovim about 70 ms after each key, while `mise run lsp:typing` timed the server's answer at under 6 ms. Answering cancelled requests sooner in the server changed nothing.
- **Cause:** Neovim's own main loop was busy. The plugin's `garden_root` listed every file in `pages/` each time blink.cmp asked whether a source was on, several times per keystroke.
- **Paved way:** When typing lags in `mise run nvim:try`, profile Neovim before you change the server: run `:lua require('jit.p').start('Fl12', '<file>')`, type, then `:lua require('jit.p').stop()`. The report names the Lua functions that held the main loop and who called them.
- **Link:** [Issue #1294 · Letters typed after `[[AI/` don't appear while the `[[` menu is open on a large garden](https://github.com/codekiln/logseq-gardener/issues/1294)
||||||| parent of f4ab9553 (fix(mise): run a worktree's own tasks and build, not the main checkout's)

## 2026-12-27 nvim:first-session stopped at a different step on each run while the computer was busy

- **Symptom:** Three runs of `mise run nvim:first-session` on the same files stopped in three places: `za on a lesson 05 recall answer didn't change the page`, the same message for lesson 07, and `the cursor's line is:` on a lesson 04 answer line where the task expected the `#card` line. `uptime` showed a load average between 20 and 45, from other agent sessions building at the same time.
- **Cause:** Not proven. The task sends keys through tmux and waits a fixed time before some of them, such as half a second between a search and `za`. On a busy computer Neovim may not have finished the earlier key by then. The lessons each run got through did pass, so the steps work. On 2026-12-29 the lesson 04 failure came back on CI, with the cursor on the last answer: `k` reached Neovim before lsg lsp folded the question over its answer. Lesson 07's `Gk` failed the same way when `k` arrived before Neovim redrew after `G`. [Issue #1834 · The LazyVim Logseq book's rehearsal fails on main](https://github.com/codekiln/logseq-gardener/issues/1834) made those steps wait with `await_still` and `await_last_card_folded`.
- **Paved way:** In the task, wait for what the next key depends on instead of sleeping a fixed time: `on_line`, `on_page`, `await_still` before a key that moves by screen rows, and `expr_true` for a fold. When a run fails, run `uptime` before you read the step. If the load average is well above the number of cores, wait for it to drop and run the task again; a step that fails the same way on a quiet computer is a real failure. Don't change the task's waits to get past a busy run without showing that the change is what made it pass.
- **Link:** [PR #1576 · open each book lesson with an Introduction that says why the practice matters](https://github.com/codekiln/logseq-gardener/pull/1576), and [Issue #1834 · The LazyVim Logseq book's rehearsal fails on main](https://github.com/codekiln/logseq-gardener/issues/1834)

## 2026-12-22 A stand-in wl-paste pasted the test picture where Neovim asked for text

- **Symptom:** `mise run nvim:first-session` stopped in lesson 07 on Wayland with `the cursor's line is: - Next step: �PNG`: `p` pasted the test picture where the copied block reference belonged.
- **Cause:** The task's stand-in `wl-paste` printed its PNG for every call except `--list-types`. Neovim reads the `+` register through the same `wl-paste`, so a paste of text got the picture. macOS passed only because `pngpaste` and `pbpaste` are separate tools.
- **Paved way:** A stand-in that a task puts on PATH handles only the calls it means to fake, and exits with an error that prints any other call, so a new call stops the run with its own name in the message. For the clipboard, `tests/clipboard-stand-in/clipboard` stands in for `wl-copy`, `wl-paste`, `pbcopy`, `pbpaste` and `pngpaste` and keeps what the session copies in files under the task's `$work` folder, so the session leaves the clipboard of the person who runs it alone. `tests/clipboard-stand-in/screenshot` puts a picture on that clipboard when a step needs one.
- **Link:** [Issue #1514 · nvim:first-session fails at lesson 07 on Wayland: the wl-paste stand-in pastes its PNG as text](https://github.com/codekiln/logseq-gardener/issues/1514)

## 2026-12-22 A copy of the build out of the worktree waited five hours for a person

- **Symptom:** The worker on Issue #1352 stopped at a permission prompt overnight, after `cargo build` and `cp target/release/lsg ~/.cache/lsg-1352-test/bin/`.
- **Cause:** It built its own LazyVim profile under `~/.cache` with `XDG_*` pointing there. Mr Boxington had deleted `target/release/lsg`, most likely to free space on a nearly full disk, so `lsg lsp` fell back to mise, which read its settings from the new `XDG_*` folders and trusted nothing. The worker then copied the build somewhere stable, outside the worktree, and the harness asked a person.
- **Paved way:** `mise run nvim:try`, which builds right before the try, keeps the garden copy in `.try/`, and pins mise's folders.
- **Link:** [Issue #1504 · Give workers one paved way to build and try lsg](https://github.com/codekiln/logseq-gardener/issues/1504)

## 2026-12-29 Keys sent to a try pane in one burst gave results a person never sees

- **Symptom:** In a `mise run nvim:try` session driven with `tmux send-keys`, `o Tab '/query'` sent at once left `-{{query }}` with the space eaten, and `Escape` followed at once by `:` stopped the pane taking commands, with `^[` pending in the status line.
- **Cause:** Neovim reads an `Escape` followed at once by another key as an Alt chord, and a completion request sent before the server saw the indent edit answered with a range one column off. A person's typing has gaps that hide both.
- **Paved way:** Send each key that changes the buffer or the mode in its own `tmux send-keys` call with a pause of a second after it, and check what the server sees with `--lua` and `request_sync` before deciding a feature is broken. Report a race you find as a bug of its own.
- **Link:** [Issue #1817 · Completion after Tab or Shift-Tab replaces a range one column off when typed without a pause](https://github.com/codekiln/logseq-gardener/issues/1817)

## 2026-12-29 A --lua script that types keys ended before its keys ran

- **Symptom:** `mise run nvim:try --lua <file>` printed nothing from a script that typed keys with `nvim_input` and read blink.cmp's menu from a coroutine. Running the same headless Neovim by hand from the garden copy exited with status 1 and a mise error saying the garden's `mise.toml` is not trusted.
- **Cause:** The task runs the script with `-c`, then `-c "qa!"`, so Neovim quits as soon as the script returns, before the main loop reads any typed key. By hand, `nvim` was mise's shim, and the shim read the garden copy's own `mise.toml` and refused it.
- **Paved way:** For a check of a single reply, use `--lua` and `request_sync`, as the lesson above says. For typed keys and a completion menu, add the steps to a check that `mise run nvim:lazyvim-check` runs, such as `tests/nvim/block_completion.lua`, where the script ends Neovim itself. When a step has to run on a garden copy, start Neovim from `.try/gardens/<garden>` with the `XDG_*` folders of `.try/lazyvim-check`, `target/release` first on PATH, and the path that `mise which nvim` prints in place of the shim.
- **Link:** [Issue #1277 · A (( menu in LazyVim can leave ((id)) with an id no block holds after `<C-n>` presses](https://github.com/codekiln/logseq-gardener/issues/1277)

## 2026-12-30 A task run in a worktree ran the main checkout's older copy

- **Symptom:** After main moved a browser check from `scripts/` into `.mise/tasks/search/browser-test.py`, `mise run search:browser-test` in a worktree failed with a bug the worktree had already fixed. The task's first line named a path in the main checkout, not in `.worktrees/`.
- **Cause:** mise reads `.mise/tasks/` in every folder above the worktree, so it also loads the main checkout's tasks. The main checkout still had the old `search/browser-test`, and its name won over the worktree's `browser-test.py`.
- **Paved way:** Check that the path on the first line a task prints is inside your worktree. When it isn't, run the worktree's task by its full name, such as `mise run search:browser-test.py`, and list the copies with `mise tasks ls | grep <name>`.
- **Link:** [Issue #2014 · A mise task run in a worktree can run the main checkout's copy of the task](https://github.com/codekiln/logseq-gardener/issues/2014)

## 2026-12-31 A browser started from a --lua try found no Chromium, and the live view had no blocks to click

- **Symptom:** A `mise run nvim:try --lua` script that started the live view and ran a Playwright script with `vim.system` failed with Playwright's "Looks like Playwright was just installed" box. Once Chromium started, the view of the garden's `Logseq` page showed no editable block, with the notice "This change shows after you save the page".
- **Cause:** The task points the `XDG_*` folders at `.try/lazyvim-check`, so Playwright looked for its browsers in a cache folder with none. And when the buffer changes the page's properties, as replacing a page's text does, the live view draws the page from its file until a save, and the browser can't edit its blocks.
- **Paved way:** Pass `PLAYWRIGHT_BROWSERS_PATH` in the `env` of `vim.system`, set to the folder Playwright uses outside the try: `$HOME/Library/Caches/ms-playwright` on macOS and `$HOME/.cache/ms-playwright` on Linux. Write a plain page of your own into `.try/gardens/<garden>/pages/` and open that page, rather than rewriting a page of the garden in the buffer.
- **Link:** [Issue #2191 · Join and delete blocks with Backspace and Delete in the live view's block editor](https://github.com/codekiln/logseq-gardener/issues/2191)

## 2026-12-31 A second try ran the shared server of the first, on the old build

- **Symptom:** After a fix, `mise run build:release` and a new `mise run nvim:try --lua <file>` on the same garden, the live view answered at the same port as before, and the browser's script still lacked the fix.
- **Cause:** Every Neovim on a garden shares one `lsg lsp --serve-garden <garden>`, and the server of the first try outlived its Neovim, so the second try's Neovim joined it instead of starting the new build.
- **Paved way:** Before a new try on a garden copy, stop the server you started for it: `pgrep -af "serve-garden .*\.try/gardens"` lists it. Check the try's server runs the new build when the behavior you test looks unchanged.
- **Link:** [Issue #2189 · Move Neovim's cursor to the block you click in the live view](https://github.com/codekiln/logseq-gardener/issues/2189)

## 2026-12-31 A --lua try on macOS found no Chromium at the path the earlier lesson gave, and one `u` undid two browser edits

- **Symptom:** A `mise run nvim:try --lua` script that waited for the client named `lsg` failed with "lsg lsp never attached". With the client found, Playwright still showed its "Looks like Playwright was just installed" box although `PLAYWRIGHT_BROWSERS_PATH` was `$HOME/.cache/ms-playwright`. Once the browser ran, two `Mod+Enter` presses each landed, and a single `undo` in the script took back both.
- **Cause:** The plugin names its client `logseq_gardener`. On macOS, Playwright keeps its browsers in `~/Library/Caches/ms-playwright`; `~/.cache/ms-playwright` is the Linux path. Headless Neovim closes an undo block only between keys a person types, so edits a script waits for with `vim.wait` join one undo block.
- **Paved way:** Find the client with `vim.lsp.get_clients({ bufnr = buf, name = "logseq_gardener" })`. Set `PLAYWRIGHT_BROWSERS_PATH` to `~/Library/Caches/ms-playwright` on macOS and `~/.cache/ms-playwright` on Linux. Check undo steps with a test that counts `workspace/applyEdit` requests, as `tests/lsp_live_view.rs` does, not with `undo` in a `--lua` try.
- **Link:** [Issue #2268 · Cycle a task's marker with Mod+Enter in the live view's block editor, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2268)

## 2026-12-31 An edit that the browser test confirmed settled as stale in real Neovim

- **Symptom:** A plugin's `host.insert` under a page's last block passed in `mise run live:plugin-browser-test`, but in a `mise run nvim:try --lua` try the block reached the buffer and the promise settled as `stale`.
- **Cause:** The browser test's stand-in for Neovim applied each edit's range exactly. Real Neovim applies an edit after the buffer's last line by adding an empty line, writing the edit over the newline before it and removing the extra line, and it reports those steps as two changes that start on the last block's line. The live view's confirmation reads those ranges. The stand-in in `plugin-browser-test.py` now reports such an edit the same way.
- **Paved way:** For a change that sends edits from the live view, try each edit at the page's first and last block in a `--lua` try. To see what Neovim sends, wrap `client.rpc.notify` in the script and print each `textDocument/didChange`'s `contentChanges` to stderr. When Neovim sends a shape the stand-in doesn't, teach the stand-in that shape.
- **Link:** [Issue #2287 · host.insert under a page's last block settles as stale in Neovim although the block lands](https://github.com/codekiln/logseq-gardener/issues/2287)

## 2026-12-31 Playwright couldn't copy HTML from a page it made with set_content

- **Symptom:** A `--lua` try that copied a list from a page in Chromium, to paste it into the live view as a person would, failed with "Cannot read properties of undefined (reading 'read')" when it read `navigator.clipboard`.
- **Cause:** `page.set_content` leaves the page at `about:blank`, which isn't a secure context, so the browser gives it no `navigator.clipboard`.
- **Paved way:** Serve the page at an `https` address with `page.route('https://web.test/', …)` and `page.goto`, grant `clipboard-read` and `clipboard-write` on the context, select the content and press `ControlOrMeta+c`. The copy then carries the `text/html` Chrome writes, styles included, and `ControlOrMeta+v` in the live view pastes it.
- **Link:** [Issue #2281 · Paste HTML from a web page as blocks in the live view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2281)

## 2026-12-31 A property edit landed in Neovim but the live view's version stayed put

- **Symptom:** In a `--lua` try, `host.upsertBlockProperty(block, 'status', 'done')` landed in the buffer, but a Playwright wait for `window.logseqGardenerLive.version` to reach the edit's version timed out.
- **Cause:** A property's key names a page, as does a `[[link]]` or `#tag` in its value. When the garden had no file for `status`, the change added a page name the prepared site depended on, so the live view kept its last drawing, and its version, until a save. Since [Issue #2443 · Draw a link to a new page in the live view as you type, before you save, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2443), a new key or link draws at once, unless the new page could change another page. Separately, `--fresh` copies the garden again and drops any plugin you wrote into the copy.
- **Paved way:** In a try that makes several property edits, use a key and value that already have pages in the garden, such as `type:: book` in logseq-encode-garden, or give a test garden files for them. Add your try plugin and its `:lsg/live-plugins` line after the last `--fresh` run.
- **Link:** [Issue #2333 · Let a live view plugin read, set and remove a block's property, as Logseq's upsertBlockProperty does](https://github.com/codekiln/logseq-gardener/issues/2333)

## 2027-01-01 A browser check's clipboard wait passed on text the clipboard never held

- **Symptom:** `mise run live:block-menu-browser-test` passed a wait for the clipboard to hold `((id))`, but a `--lua` try in real Neovim showed the block menu copied `- ((id))`.
- **Cause:** The wait was `page.wait_for_function('() => navigator.clipboard.readText().then(text => …)')`. The function returns a promise, and Playwright's Python `wait_for_function` counts the promise itself as a true value, so the wait ends at once whatever the clipboard holds.
- **Paved way:** Read the clipboard with `page.evaluate('() => navigator.clipboard.readText()')` in a Python loop and compare the whole text, as `wait_clipboard` in `.mise/tasks/live/block-menu-browser-test.py` does, or assert the exact text right after the wait.
- **Link:** [Issue #2331 · Right-click a block's bullet in the live view for Logseq's block menu](https://github.com/codekiln/logseq-gardener/issues/2331)

## 2027-01-01 A --lua try's browser edits never reached the buffer

- **Symptom:** A `mise run nvim:try --lua` script that ran a Playwright script with `vim.system(...):wait()` saw the live view's keys do nothing: the buffer it printed afterwards was unchanged, though `mise run live:palette-browser-test` passed with the stand-in Neovim.
- **Cause:** `:wait()` blocks Neovim's event loop, so the `workspace/applyEdit` requests that `lsg lsp` sent while the browser ran waited unanswered until the script had printed the buffer.
- **Paved way:** Start the browser script with a callback, `vim.system(cmd, opts, function(result) done = result end)`, and wait with `vim.wait(timeout, function() return done ~= nil end)`, which keeps answering the language server.
- **Link:** [Issue #2334 · Find and run the live view's commands in a palette with Mod+Shift+P, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2334)

## 2027-01-01 An edit that removed every block settled as stale although it landed

- **Symptom:** In a `--lua` try, selecting every block in the live view and pressing `Backspace` emptied the buffer, but the browser reported that the page changed in Neovim before the change arrived. The end-to-end test in `tests/lsp_live_view.rs` passed.
- **Cause:** Neovim keeps one empty line in a buffer an edit empties, so the buffer's text is `"\n"`, while the planned text is `""`. The test's stand-in applies the edit's range exactly and gets `""`.
- **Paved way:** For an edit that can empty a page, try it in real Neovim. `blocks::holds` now counts Neovim's one empty line as an empty page.
- **Link:** [Issue #2341 · Show an empty page in the live view after every block is deleted, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2341)

## 2027-01-01 A palette command changed the first selected block and settled the second as stale

- **Symptom:** In a `--lua` try, a plugin's palette command run on two selected blocks called `host.upsertBlockProperty` on each name in `blocks`. The first landed; the second settled as `stale`, although `mise run live:palette-browser-test` had passed.
- **Cause:** A block name without a `uuid` holds only for the page version it comes from. The first edit made a new version, so the second name was old. The browser test only checked the names the callback received, not edits made with each of them.
- **Paved way:** When a try or test has a plugin act on several blocks, give the blocks `id::` properties or change one block, and check every result, not only the first. Read with `host.text` freely: reads make no new version.
- **Link:** [Issue #2364 · Let a live view plugin change several blocks from names of one page version](https://github.com/codekiln/logseq-gardener/issues/2364)

## 2027-01-01 A zoom that followed its block in the browser test lost it in real Neovim

- **Symptom:** `mise run live:zoom-browser-test` kept the live view zoomed into a block while the stand-in Neovim added a block above its parent and changed its child. In a `--lua` try that made the same two changes with `nvim_buf_set_lines`, the view fell back to the whole page.
- **Cause:** The stand-in sends each change as its own `didChange`, and the live view redraws each as a small splice. Real Neovim's client waits a moment and sends both in one, so the redraw removed the parent and added it back beside the new block, and the browser had no element that paired with the old one.
- **Paved way:** For a change that follows a block through redraws, make two changes at once in the browser test, with `neovim.change(None, new_text)`, and try the same two changes back to back in a `--lua` try, with a `vim.wait` after them so the client sends them.
- **Link:** [Issue #2387 · Zoom into a block with Mod+. and out with Mod+, in the live view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2387)

## 2027-01-01 Neovim reported a new line as a change to the next block's first line

- **Symptom:** A plugin command set `type:: book` on three selected blocks in a `mise run nvim:try --lua` try. The first and last landed, and the middle block settled as `stale`, though `mise run live:plugin-browser-test` passed the same case.
- **Cause:** To add `  type:: book` after `- Dune`, real Neovim sent a change that replaced the next line, `- Piranesi`, with `  type:: book\n- Piranesi`. A rule that read the change's range marked `- Piranesi` as changed. The browser test's stand-in for Neovim reports the smallest range instead.
- **Paved way:** To learn which lines a change really altered, compare the text before and after it line by line with `blocks::change`, as `live/history.rs` does, rather than trusting the range. To see Neovim's ranges, wrap `client.rpc.notify` in the `--lua` script and print each `textDocument/didChange`'s `contentChanges`.
- **Link:** [Issue #2364 · Let a live view plugin change several blocks from names of one page version](https://github.com/codekiln/logseq-gardener/issues/2364)

## 2027-01-01 A zsh `:r` modifier cut CSS written after `$VAR`

- **Symptom:** The site drew a block's light background color in the dark theme too, though the stylesheet's source seemed to hold a dark rule.
- **Cause:** The rule was appended with `printf '%s' "$LIGHT:root[...]{...}"` in zsh, where `$LIGHT:r` is a modifier that drops the text after the last dot of the value, so part of the light rule and the start of the dark selector went missing.
- **Paved way:** Write CSS and other text with `:` after a variable through Python or a quoted heredoc, or write `${LIGHT}:root`. Check a theme change in the published page with Playwright: `new_page(color_scheme='dark')` and `getComputedStyle` on the element, not only a screenshot.
- **Link:** [Issue #2373 · Draw a block's background color, and pick one from the live view's block menu, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2373)

## 2027-01-01 A `--lua` try of a live view edit got `bad edit` on a real garden's page

- **Symptom:** A `mise run nvim:try --garden <logseq-encode-garden> --lua` try posted an edit to the live view and got `400 bad edit`, though the browser test passed. The page's settings held `"version":null`.
- **Cause:** The view draws a page from its file, and edits nothing on it, while the page waits for a save: here because another page embeds its blocks, and on a second page because it holds flashcards. Many pages of a real garden do one or the other. The script sent the null version.
- **Paved way:** Read `version` and `wait` from the page's `<script data-lsg-live>` settings first. To try an edit, write a plain page into the garden's copy under `.try/gardens/`, such as `- a\n\t- b\n`, and open that page. Encode a `source` with a space before you put it in a query.
- **Link:** [Issue #2445 · Add Logseq's page menu items to More in the live view](https://github.com/codekiln/logseq-gardener/issues/2445)

## 2027-01-01 A new namespace page in a `--lua` try showed no Hierarchy

- **Symptom:** A `mise run nvim:try --garden <logseq-encode-garden> --lua` try typed `[[Stone2452/Cherry]]`, and the live view's new page `Stone2452/Cherry` had no Hierarchy section, though the same page in a test garden had one.
- **Cause:** logseq-encode-garden sets `:lsg/hierarchy-rows :with-files`, so a Hierarchy lists only pages with a file, and neither `Stone2452` nor `Stone2452/Cherry` has one. A fresh preparation draws the page the same way.
- **Paved way:** Before you check a page's Hierarchy in a try, read the garden's `:lsg/hierarchy-rows` in `logseq/config.edn`. Compare the live page with a fresh preparation in a one-page-render test rather than with what you expect the section to hold.
- **Link:** [Issue #2452 · Open a new page from its link in the live view before you save, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2452)
