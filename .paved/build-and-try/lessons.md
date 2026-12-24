# Lessons from building and trying lsg

Each entry records what an agent ran into while building or trying `lsg`, newest first. Add yours at the top, in the pull request you are on, with the headings below. `mise run try:doctor` prints the latest entries.

## 2026-12-22 A stand-in wl-paste pasted the test picture where Neovim asked for text

- **Symptom:** `mise run nvim:first-session` stopped in lesson 07 on Wayland with `the cursor's line is: - Next step: �PNG`: `p` pasted the test picture where the copied block reference belonged.
- **Cause:** The task's stand-in `wl-paste` printed its PNG for every call except `--list-types`. Neovim reads the `+` register through the same `wl-paste`, so a paste of text got the picture. macOS passed only because `pngpaste` and `pbpaste` are separate tools.
- **Paved way:** A stand-in that a task puts on PATH handles only the calls it means to fake, and exits with an error that prints any other call, so a new call stops the run with its own name in the message. For the clipboard, `scripts/clipboard-stand-in/clipboard` stands in for `wl-copy`, `wl-paste`, `pbcopy`, `pbpaste` and `pngpaste` and keeps what the session copies in files under the task's `$work` folder, so the session leaves the clipboard of the person who runs it alone. `scripts/clipboard-stand-in/screenshot` puts a picture on that clipboard when a step needs one.
- **Link:** [Issue #1514 · nvim:first-session fails at lesson 07 on Wayland: the wl-paste stand-in pastes its PNG as text](https://github.com/codekiln/logseq-gardener/issues/1514)

## 2026-12-22 A copy of the build out of the worktree waited five hours for a person

- **Symptom:** The worker on Issue #1352 stopped at a permission prompt overnight, after `cargo build` and `cp target/release/lsg ~/.cache/lsg-1352-test/bin/`.
- **Cause:** It built its own LazyVim profile under `~/.cache` with `XDG_*` pointing there. Mr Boxington had deleted `target/release/lsg`, most likely to free space on a nearly full disk, so `lsg lsp` fell back to mise, which read its settings from the new `XDG_*` folders and trusted nothing. The worker then copied the build somewhere stable, outside the worktree, and the harness asked a person.
- **Paved way:** `mise run nvim:try`, which builds right before the try, keeps the garden copy in `.try/`, and pins mise's folders.
- **Link:** [Issue #1504 · Give workers one paved way to build and try lsg](https://github.com/codekiln/logseq-gardener/issues/1504)
