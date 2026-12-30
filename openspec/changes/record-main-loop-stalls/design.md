## Context

[Issue #1638](https://github.com/codekiln/logseq-gardener/issues/1638) reports letters typed after `[[AI/` that never appeared, with a block cursor on the window's first row. [PR #1631](https://github.com/codekiln/logseq-gardener/pull/1631) removed the largest cost on Neovim's main loop while typing, and two later sessions of tries, with codekiln's own Neovim configuration and with `mise run nvim:try` on Neovim 0.13.0, couldn't reproduce the report. The explanation that fits best is a Neovim whose main loop had stopped, such as one held at a Press ENTER prompt while its memory grew ([dotfiles #962](https://github.com/codekiln/dotfiles/issues/962)). Nothing recorded the state of that Neovim, so the explanation can't be checked.

## Goals / Non-Goals

**Goals:**

- When the main loop stops while codekiln types in a Logseq page, leave a record that tells a held prompt or a memory problem apart from slow work on the loop.
- Cost nothing while Neovim is idle, and next to nothing while typing.
- Work with no configuration, per [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md).

**Non-Goals:**

- Fixing the stall itself: its cause isn't known.
- Profiling which function held the loop. `.paved/build-and-try/lessons.md` already says how to profile with `jit.p` once a stall can be reproduced.
- Watching Neovim from outside, such as from another process. A held Neovim can't answer, so the record is written when its loop runs again.

## Decisions

- **A repeating `vim.uv` timer that measures its own lateness.** A timer callback runs on the main loop, so when the loop stops, the callback runs late, and the lateness is the stall's length. The timer ticks every 200 ms; a tick that comes 1000 ms or more after the one before records a stall. Alternatives: `vim.on_key` timestamps measure gaps between keys, which a person's pauses also make; a hook in `nvim_set_decoration_provider` runs only on redraws, which a held prompt may skip.
- **Watch only in insert mode in a buffer with a `logseq_gardener` client.** A `ModeChanged` autocommand starts the timer when insert mode begins, keeps it through a command run with `<C-o>` (mode `niI`, then `c` for a `:` command) and a Press ENTER prompt (mode `r`), and on any other mode checks one last time and stops it. The report is about typing, and an idle Neovim does no work. `InsertEnter` and `InsertLeave` were the first choice, but a try in LazyVim showed that `<C-o>` stopped the watch for the rest of the insert, because the return to insert mode fires no `InsertEnter`.
- **Record the mode and memory when the loop runs again.** `nvim_get_mode()` gives the mode and whether Neovim is blocked on input; `vim.uv.resident_set_memory()` gives memory. Those tell the two explanations apart.
- **A log file plus `:checkhealth lsg`, and one warning per session.** The file outlives a Neovim that had to be killed. The warning, at two seconds, tells codekiln that evidence exists without a message on every short pause. Alternative: a `:Lsg stalls` command, which would need a key or command row in the audit for a diagnostic.
- **An option to turn it off.** `stall_log = false` stops the timer, for a person who doesn't want the file.

## Risks / Trade-offs

- [A busy computer, such as a full build, makes the loop late without anything wrong in Neovim] → the line records memory and mode, and the log is read alongside what the computer was doing; the threshold of one second keeps ordinary load out.
- [The log grows without limit] → a line is written at most once a second and only during a real stall, so the file stays small; a person can delete it at any time.
- [Laptop sleep while in insert mode looks like a long stall] → the line still records it; a stall of minutes with normal memory reads as sleep. The warning shows once per session at most.
