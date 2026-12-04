# Lesson notes: lsg in LazyVim

Raw notes from a live lesson in tmux (guiding agent in the left pane, learner in nvim in the right pane). These notes feed a future `lsg/Tutorial/...` series and, later, a skill that guides a learner.

## Setup observed (2026-12-04)

- Learner's garden: `~/ghq/github.com/codekiln/logseq-garden` (1336 pages).
- `lsg` in the learner's shell: mise install 0.0.83. The agent's own shell inside the logseq-gardener checkout resolves a stale `target/release/lsg` 0.0.28 first. A teacher agent should check the version from the learner's environment, not its own.
- LazyVim config: `~/.config/nvim/lua/plugins/logseq-gardener.lua` adds `<leader>j{j,t,y}` journals, `<leader>y{r,e}` copy block ref/embed, `<leader>t` task cycle, `<leader>p{a,b,c}` priority, and LSP folding with `collapsed:: true` closed on open.
- Teaching page: `pages/My___Repo.md` — short, many `[[links]]`, familiar to the learner.

## Lesson plan

1. Open a page, confirm the server attached, follow a link (`gd`), come back (`<C-o>`), hover (`K`).
2. References (`gr`) — who links here; references from plain text vs from a link.
3. Find pages (`<leader>sS`), outline (`<leader>ss`), folds (`za`, `zM`, `zR`).
4. Journals (`<leader>jj`, `[[today` completion).
5. Writing: `[[` completion, `#` tags, `((` block refs, `<leader>yr`.
6. Tasks and priorities (`<leader>t`, `<leader>pa`).
7. Restructuring: rename (`<leader>cr`), create page / turn block into page (`<leader>ca`), `:wall`.

## Log

### Lesson 1

- Friction: the learner's new pane opened in `logseq-gardener` (the tool repo), not `logseq-garden` (the garden). The names differ by two letters. The teacher should read the pane's folder (`tmux list-panes -F '#{pane_current_path}'`) before giving a relative path, and the tutorial should start with `cd` into the garden.

## Writing standard for the tutorial (from codekiln's rules)

Sources: `My/AI/Rule/How to Communicate Effectively With Me` and its children in logseq-encode-garden, especially "Avoid Excessive Detail and Superfluous References", "Omit Ordinal Numbers Unless They Set a Structure for the Document", "State the Positive", "No Recipe in the Cake"; page shape from `Logseq/Entity/Diataxis/Tutorial`.

- No counts, sizes or timings in tutorial prose. Say what the learner sees: "each page that links to Pear changes", "the hover shows how many places link here". Exact expected results (file lists, diffs) live in test fixtures, where a failing test reports when they go stale.
- Step headings in `## Steps` may be numbered because the page shape sets that structure. Avoid ordinals elsewhere.
- One action per sentence; the expected result right after it; "Notice that…" for what to look at.
- State what happens; skip what doesn't happen unless the learner would otherwise get it wrong.
- No sentences about how the tutorial was written or why it was designed this way.
- Pointers: a link the reader can follow in nvim (`gd` on a `[[link]]` works in the garden; outside it use a URL or path).

Decision (2026-12-04): practice material lives in the docs garden. Journals on the docs site are fine. Learner edits happen in a worktree or clone and are thrown away.

Issues: https://github.com/codekiln/logseq-gardener/issues/839 (tutorial series), https://github.com/codekiln/logseq-gardener/issues/840 (no counts or ordinal framing in prose).

Decision (2026-12-04): docs journals are a project log. As agents address issues, they add a short entry, person to person, changelog voice, with a link to the issue or PR.

Decision (2026-12-04): tutorial voice is personal, one teacher to one learner, the way a piano teacher talks in a lesson: "you", "let's", "I", what to look at, what to do if it doesn't work, which habit matters most. Plain words; no metaphors.

Lesson 1 drafted: `logseq-gardener-docs/pages/lsg___Tutorial___Neovim___Follow Links Between Pages.md`. Docs journals turned on (`:feature/enable-journals? true`, `--journals` in `docs:site`); first entry `journals/2026_12_04.md`.

Lesson 1 revised to the style in `book-style.md` (LazyVim for Ambitious Developers): mnemonics with bold letters, the teacher's own habits, the fix in the step where a problem shows, a text diagram of the jump path, a closing summary that names the next lesson. `<Space>cl` replaces `:LspInfo` (LazyVim maps it to "Lsp Info" in `lazyvim/plugins/lsp/init.lua`). Screenshots are still to come: LSP info window, `K` hover, landing after `gd`, grey embed text, landing on the embedded block. Plan: nvim in a fixed-size tmux pane, `tmux capture-pane -e`, converted with charmbracelet/freeze (not installed yet).

Decision (2026-12-04): the tutorials keep the Diataxis tutorial form (one action per step, the result the learner sees, little explanation, every step must work) and borrow only the book's voice: first person, personal, candid about awkward keys, light humour about the tools, the teacher's own habits. The book's explanations, history and asides stay out of the tutorials; they belong in explanation pages.

Decision (2026-12-04): memory aids belong in the tutorial. Give each key its mnemonic; when a key has none, say so and give whatever helps recall it, such as where the key comes from. These count as teaching, not as explanation to cut.

## Design findings

Principle (2026-12-04, codekiln): writing the tutorial is a test of lsg's design. When a step is hard to teach or hard to remember, question lsg before writing around it. If we can't teach a feature in a way people remember, redesign the feature. Record each finding here, then file it as an issue under #839.

- Withdrawn (2026-12-04): a proposed Neovim plugin for lsg's commands. The tutorials assume codekiln's LazyVim setup, `chezmoi/dot_config/nvim/lua/plugins/logseq-gardener.lua` in codekiln/dotfiles, which binds the commands under `<leader>j`, `<leader>y`, `<leader>t` and `<leader>p` and names them in which-key. Readers who set up lsg another way use the how-to.

Decision (2026-12-04): codekiln is the first audience. Tutorials assume codekiln's setup. codekiln/dotfiles is private, so the published how-to should suggest the same keys codekiln uses, and the tutorial links the how-to.

Decision (2026-12-04): a tutorial helps a person learn. "Teach" is for a person working with another person; leave it off documents and agents.
