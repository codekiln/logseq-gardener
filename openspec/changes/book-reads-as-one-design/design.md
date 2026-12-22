## Context

The book is the landing page [LazyVim Logseq for Ambitious Developers](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/), three lessons under it, and a separate older tutorial, [Follow Links Between Pages](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/Follow-Links-Between-Pages/). Two pull requests changed it on 2026-12-19 and 2026-12-20, and this design builds on both:

- [PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) answers most of codekiln's notes in [#1191](https://github.com/codekiln/logseq-gardener/issues/1191): term pages, hidden recall answers, source labels on keys, "Where you are", and the style rules in `experiments/neovim-tutorial/book-style.md`.
- [PR #1202 · open the docs site with the book, and the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/pull/1202) opens the docs site with the book and the book with why Logseq and why Neovim, using real example pages under `Foods/Fruits`.

Those pull requests fixed sentences and left the shape of the book undecided, so the same problems came back: the standalone tutorial repeats the lessons, pages are named in backticks, claims about Vim have no source, and a sentence codekiln flagged on 2026-12-18 ("The indent is a tab, as Logseq writes it") was still there on 2026-12-19. This design decides the shape once.

The book's goal, from [#1201](https://github.com/codekiln/logseq-gardener/issues/1201): help a reader who knows Vim, and preferably LazyVim, learn knowledge gardening in Logseq's format. The keymaps are the means. Its model and voice are in `.claude/rules/goals.md`: Dusty Phillips's [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/), first person, candid, a Diátaxis tutorial.

## Goals / Non-Goals

**Goals:**

- A reader meets each instruction once, in the lesson that owns it, and every later mention links back there.
- The book reads in one direction: each lesson starts where the previous one ended, and Navigate comes before Write.
- The book leans into Logseq: pages are links the reader can follow, in Neovim and on the published site.
- Every claim can be checked: claims about editors link their documentation, and claims about the screen match what `mise run nvim:first-session` sees.
- A problem codekiln has flagged once stays fixed.
- The whole book is planned, so the plugin's keymaps each have a lesson or a stated reason they're outside the book.

**Non-Goals:**

- Taking the lessons into Neovim with `:Tutor lsg` ([#1197](https://github.com/codekiln/logseq-gardener/issues/1197)). The lessons stay Logseq pages first; this design keeps each step one action and one result so the Tutor files can be generated later.
- Recall questions as Logseq flashcards reviewed in LazyVim ([#1171](https://github.com/codekiln/logseq-gardener/issues/1171)) were a non-goal of this plan. Once #1171 added the review, [Issue #1433 · Book lesson: review flashcards in LazyVim, and turn recall questions into cards](https://github.com/codekiln/logseq-gardener/issues/1433) added lesson 09 and made each recall question a `#card` block, which moved Tend the Garden to lesson 10.
- `:Lsg tutorial` to open the first Navigate lesson ([#1200](https://github.com/codekiln/logseq-gardener/issues/1200)). Until it ships, lesson 01 gives the path.

## Decisions

### 1. The book has two parts: Navigate, then Write

codekiln proposed the phases in [#1197](https://github.com/codekiln/logseq-gardener/issues/1197#issuecomment-7856822805), and codekiln's own notes on LazyVim for Ambitious Developers follow the same order: "Getting Around" comes before "Basic Editing". Moving around pages that exist needs no made-up page, so the reader learns `K`, `gd`, `gr` and `Ctrl-o` before writing anything.

- **Navigate** happens on the lesson pages themselves, in the copy of `logseq-gardener-docs` that lazy.nvim already cloned with the plugin, at the plugin's release tag. The reader reads in one window: the lesson is the page that moves, `gd` leaves it and `Ctrl-o` comes back. Nothing is saved, so the plugin's copy stays clean for `:Lazy update`.
- **Write** happens in the reader's own garden, as #1174 decided. The lesson stays beside the garden: the published site in a browser, or a Neovim split with `:setlocal winfixbuf` on the lesson window. A reader with no garden uses the optional practice copy, offered once, collapsed, in the first Write lesson.

The plan, with what each lesson owns. Lesson numbers are the reading order. Lesson pages use the hyphenated names that [PR #1170 · plan hyphenated docs page names](https://github.com/codekiln/logseq-gardener/pull/1170) planned, as lessons 01 to 03 already do.

| Part | Lesson | The gardening practice | Owns |
|---|---|---|---|
| — | Landing page | Why Logseq, why Neovim, how to read the book | What `lsg` is, the audience and prerequisites (knowing Vim, with a link to LazyVim for Ambitious Developers), the two reading layouts, the list of lessons |
| — | 01 Install lsg and Open the Book | Get the tools and open the first page | The plugin file, `:Lazy` install, `:Lsg status` and `<Space>snl`, opening lesson 02 in the plugin's copy of the docs graph |
| Navigate | 02 Follow a Link and Come Back | Read a garden by its links | `K` (preview), `gd` on a link, a page-valued property and a block embed, `Ctrl-o` and `Ctrl-i`, the inlay hint after a block reference |
| Navigate | 03 See What Links Here | Find the pages that mention this one | `gr`, `\u` (unlinked references), `\h` (hierarchy), namespaces as on-disk neighbours, the namespace page's count |
| Navigate | 04 Find a Page, a Keymap and a Fold | Find your way around a large garden | `<Space>sk`, `\p` and `\P`, `<Space>ss` and `<Space>sS`, folding blocks (`za`, `zc`, `zo`, `zM`, `zR`) and `collapsed::` |
| Write | 05 Capture and Nest a Thought | Write today's note | `\jj`, `\jy`, `\jt`, `]j` and `[j`, the outline keys (Enter, `o`, Tab, Shift-Tab, Alt-j, Alt-k, `gq`), the block and its indent, `:wall`; the optional practice copy |
| Write | 06 Link the Things You Keep | Connect a note to a project or a person | Completing `[[` part by part, including `[[lsg/`, making a page by linking it, the page's file name on disk |
| Write | 07 Tag and Reference Blocks | Reuse a thought in another place | `tags::` and other properties, `\yr`, `\ye` |
| Write | 08 Track Tasks | Keep track of what to do | `\t`, `\a`, `\b`, `\c` |
| Write | 09 Remember What You Learn | Keep what you want to remember as flashcards, and review each card when it's due | `#card`, `{{cloze}}`, `{{cards}}`, `\f`, `:Lsg cards`; the recall questions of every lesson as cards in one deck |
| Write | 10 Tend the Garden | Rename, merge and split pages as the garden grows | What the plugin supports for renaming and merging pages and turning a block into a page; what it can't do yet is listed on the book plan page with its issue |

The book plan page, [lsg/LazyVim-Logseq-Book-Plan](https://codekiln.github.io/logseq-gardener/lsg/LazyVim-Logseq-Book-Plan/), holds this table as the source of truth. The landing page lists the lessons by part.

### 2. Each lesson owns what it teaches, and later lessons link back

A keymap, command or setup step is explained in exactly one lesson. A later lesson uses it by name with a link, as `book-style.md` already asks ("Use a key from an earlier lesson by name, with a link"). The landing page and lesson 01 own all setup; no other lesson repeats a clone, an install or a status check.

`scripts/docs.py` reads the plugin's default `keys` table in `lua/lsg/init.lua`, its fold keys, and the `:Lsg` subcommands in `lua/lsg/commands.lua`, then checks each against the book plan page: owned by exactly one lesson, or listed as outside the book with a reason. This is the check codekiln asked for in [#1199](https://github.com/codekiln/logseq-gardener/issues/1199) ("fails when no lesson teaches it"), and it also fails when two lessons claim the same keymap, which is how repetition starts.

### 3. "Follow Links Between Pages" becomes lesson 02

The standalone tutorial already practises on real links in the docs graph: a `[[link]]`, a `see-also::` property and a block embed, with the `Ctrl-o` and `Ctrl-i` drawing. That is lesson 02's content. Its setup steps (clone, worktree, `<Space>cl`) go, because lesson 01 owns setup and `:Lsg status` already shows that the server reads the graph.

Lesson 02's links move into the lesson page itself, so the reader practises on the page they are reading: the lesson links [lsg](https://codekiln.github.io/logseq-gardener/lsg/) (the docs home page), [lsg/How-To/Install-with-mise](https://codekiln.github.io/logseq-gardener/lsg/How-To/Install-with-mise/), and a block embed. The detour through `see-also::` stays, written as "there and back": the step says to follow the link, look at one named thing, and press `Ctrl-o` to return to the quoted line.

The old page is deleted, and its name becomes an `alias::` of lesson 02, so `[[lsg/Tutorial/Neovim/Follow-Links-Between-Pages]]` links elsewhere in the graph still land on the lesson. The implementer checks that `lsg publish` keeps the old URL working through the alias; if it doesn't, that is filed as an `lsg` issue and the old URL is listed in the pull request as changed.

### 4. Pages are links; backticks are for what the reader types

A page of the graph is written `[[Page]]`. Code formatting is for characters the reader types, keys, and file paths in a lesson about files on disk. This answers codekiln's "the tutorial needs to lean into logseq more, not describe it with backticks." `scripts/docs.py` fails a book page that puts a page name of the graph in backticks outside a code block or a typed example; the check looks up each backticked phrase in the graph's page names, so it needs no list kept by hand.

### 5. Claims about editors link their source

Every statement about how Vim, Neovim, LazyVim or a LazyVim plugin behaves, or where a key comes from, links the documentation that supports it. For `K`: Vim's [`:help K`](https://vimhelp.org/various.txt.html#K) says `K` runs a program to look up the keyword under the cursor, and Neovim's [`K-lsp-default`](https://neovim.io/doc/user/lsp.html#K-lsp-default) maps `K` to the language server's hover. LazyVim keys link [LazyVim's keymap list](https://www.lazyvim.org/keymaps). A claim with no source found is cut. This extends #1195's rule that every key says where it comes from.

### 6. Every step names its target exactly, and every detour comes back

- A step names what the cursor goes on by quoting the exact text, such as "put the cursor on `[[lsg/How-To/Install-with-mise]]` under the heading Get Started". "The same link" and "the nested block" are not allowed.
- A step that sends the reader to another page says in the same step how to return. The next step starts where the reader returns.
- A step that leaves the reader in a different mode says so, and the next key's step names the mode it needs (from #1195).

### 7. Each lesson starts where the last one ended

Each lesson's "Where you are" is the previous lesson's final state. Each Navigate lesson ends with the cursor on the link to the next lesson, and the last step is `gd`, so the reader walks the book with the keys it teaches. Lesson 04's last step links to lesson 05 and explains the switch to the Write layout. `mise run nvim:first-session` runs all lessons in order in one Neovim session, so a lesson that assumes a different start fails the rehearsal.

### 8. The text matches the screen, or says where it differs

What a lesson says the screen shows is what `nvim:first-session` checks. When a known bug can change the screen, the step says what the reader may see, what to do, and links the issue. Lesson 03's claim that the `[[` menu shows nothing after `[[Weekend Plan` is wrong in codekiln's LazyVim, where it listed buffer words ([#1194](https://github.com/codekiln/logseq-gardener/issues/1194)). In the new plan that step moves to lesson 06, says the menu may list words from the page instead of page names, and links #1194. When #1194 is fixed, the note goes. When a step needs a workaround the reader would have to remember, the plugin changes instead, as [#1159](https://github.com/codekiln/logseq-gardener/issues/1159) and `goals.md` ask, and the lesson is rehearsed again.

### 9. A flagged problem stays fixed

codekiln flagged "The indent is a tab, as Logseq writes it" in #1191 on 2026-12-18 and found it unchanged on 2026-12-19. Two things stop that from happening again:

- **A feedback ledger.** The book plan page gets a section that lists every comment codekiln has made on the book, with its link and the lesson and rule that answer it. Before a book pull request merges, the author reads each ledger entry against the new text and records the check in the pull request. `.rulesync/rules/priorities.md`, which every agent reads before it writes a lesson, links the ledger. An author who runs the `codekiln-review` skill on a book pull request passes the ledger's link to the agent doing the review, because the skill comes from codekiln's dotfiles and can't find the ledger by itself.
- **Rejected phrases.** `book-style.md` gets a list of phrases codekiln rejected, each with the rewrite rule. `scripts/docs.py` fails a book page that contains one. A rule that can't be matched as a phrase, such as "never refer to earlier work by description alone", stays in the ledger and the style guide.

### 10. Answers to codekiln's comments

Numbers match the ledger. "#1191" means a note in [Issue #1191 · Collect codekiln's feedback on the LazyVim Logseq tutorial](https://github.com/codekiln/logseq-gardener/issues/1191). Comments from 2026-12-19 came through the managing agent from codekiln's line comments on the pages in `main`.

| # | Comment | Where | Answer |
|---|---|---|---|
| 1 | Follow Links steps 1–2 repeat the setup the lessons give | 2026-12-19 | Decisions 2 and 3: setup belongs to lesson 01; the page becomes lesson 02 without it |
| 2 | `Get started` in backticks; make it a regular link | 2026-12-19 | Decision 4 |
| 3 | The claim about `K` needs a link | 2026-12-19 | Decision 5 |
| 4 | "keep your cursor on the same link" is ambiguous | 2026-12-19 | Decision 6 |
| 5 | Link the `see-also::` page and bring people there and back | 2026-12-19 | Decisions 3 and 6 |
| 6 | `lsg.md` in backticks; link [lsg](https://codekiln.github.io/logseq-gardener/lsg/) | 2026-12-19 | Decision 4 |
| 7 | Lesson 03 "The menu has nothing to offer" disagrees with the real menu | 2026-12-19, #1194 | Decision 8 |
| 8 | The book needs continuity, integrity and design; nothing said twice | 2026-12-19 | Decisions 1, 2 and 7 |
| 9 | `:Lsg status` cuts the path off | #1191 | Lesson 01 owns it; #1195 sends the reader to `<Space>snl`; [#1192](https://github.com/codekiln/logseq-gardener/issues/1192) tracks the plugin fix |
| 10 | Heading "Make a LazyVim that reads its own folders" | #1191 | Answered in #1195; ledger entry and rejected phrase (Decision 9) |
| 11 | Why a second LazyVim? | #1191 | #1195 drops it; Decision 1 puts the optional practice copy once, in lesson 05 |
| 12 | `opts = {}` wording; say what the plugin does first | #1191 | Lesson 01 opens with what the plugin does; the landing page says why |
| 13 | "Start Neovim once to install everything" | #1191 | Answered in #1195; rejected phrase |
| 14 | The definition of a graph is wrong | #1191 | The term page [lsg/Graph](https://codekiln.github.io/logseq-gardener/lsg/Graph/) owns it; lessons link it |
| 15 | The practice copy is a pain | #1191 | Decision 1: optional, collapsed, once, only for Write |
| 16 | "one key" for a key sequence | #1191 | "keymap" everywhere, term page [lsg/Keymap](https://codekiln.github.io/logseq-gardener/lsg/Keymap/) |
| 17 | Local leader is undefined | #1191 | Term page [lsg/Local-Leader](https://codekiln.github.io/logseq-gardener/lsg/Local-Leader/), linked at first use in each lesson |
| 18 | "note" for a block | #1191 | "block" everywhere, term page [lsg/Block](https://codekiln.github.io/logseq-gardener/lsg/Block/) |
| 19 | Don't teach Vim basics | #1191 | The landing page owns the prerequisite (Decision 1 table) |
| 20 | Recall answers sit next to the questions | #1191 | Collapsed answers from #1195; `#card` blocks from #1433 |
| 21 | Pair each question with its answer | #1191 | From #1195; `docs.py` checks it |
| 22 | Say where each feature comes from | #1191 | Source labels from #1195, now with a link (Decision 5) |
| 23 | `<Space>sk` deserves its own heading and drawing | #1191 | Lesson 04 owns it |
| 24 | Nobody cares about "a server" | #1191 | Rejected phrase in goals; the server is named only where the reader acts |
| 25 | "read a page" isn't a learning goal | #1191 | Goals name the skill, as in #1195 |
| 26 | "write" means save | #1191 | "save" everywhere |
| 27 | Learning goals read like word salad | #1191 | Each lesson's goal is its gardening practice (Decision 1 table) |
| 28 | "the nested block" is vague | #1191 | Decision 6 |
| 29 | Orient the reader first | #1191 | "Where you are", now tied to the previous lesson (Decision 7) |
| 30 | Give each sentence a subject that can do its verb | #1191 | From #1195; ledger entry |
| 31 | `K` needs Normal mode after Insert mode | #1191 | Decision 6 |
| 32 | Say what to keep; show the link as a link | #1191 | Decisions 4 and 6 |
| 33 | Where does the reader read the lesson? | #1191 | Decision 1: one layout per part, on the landing page |
| 34 | "Weekend Plan" means nothing to a reader | #1191 | Lesson 06 links a project and a person a reader would keep, with the reason |
| 35 | Navigation depends on a made-up page | #1191 | Decision 1 |
| 36 | "The indent is a tab, as Logseq writes it" | #1191 | Term page [lsg/Logseq-Markdown](https://codekiln.github.io/logseq-gardener/lsg/Logseq-Markdown/) states the rule; rejected phrase (Decision 9) |
| 37 | Show namespace completion part by part | #1191 | Lesson 06 owns it |
| 38 | Logseq pages first, Tutor later, one source, phases | [#1197](https://github.com/codekiln/logseq-gardener/issues/1197#issuecomment-7856822805) | Decision 1; Tutor is a non-goal |
| 39 | Recall questions should become flashcards | [#1199](https://github.com/codekiln/logseq-gardener/issues/1199) | Lesson 09 and `#card` recall questions, from #1433 |
| 40 | Follow Links repeats the book; start Navigate from it | #1199 | Decision 3 |
| 41 | "where's the rest of the tutorial?" | #1199 | Decision 1 plans every lesson; Decision 2's coverage check |
| 42 | The goal is knowledge gardening; keymaps are the means | [#1201](https://github.com/codekiln/logseq-gardener/issues/1201) | Each lesson is named for a gardening practice |
| 43 | The tutorial is front and center on the docs site | #1201 | From #1202 |
| 44 | Open with what `lsg` is, why Logseq, why Neovim | #1201 | From #1202; the landing page owns it |
| 45 | Start in the reader's existing setup | [#1174](https://github.com/codekiln/logseq-gardener/issues/1174) | From #1195; Decision 1 |
| 46 | A clumsy step is a plugin problem | [#1159](https://github.com/codekiln/logseq-gardener/issues/1159) | Decision 8 |
| 47 | Mnemonics, the book's voice, Diátaxis shape | `.claude/rules/goals.md` | Kept from `book-style.md` |
| 48 | Learn to move before learning to edit | codekiln's [LV4AD notes](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD.md) | Decision 1 |
| 49 | "The indent is a tab, as Logseq writes it" again: "i think I commented on this yesterday" | 2026-12-19, repeat of 36 | Decision 9 |
| 50 | "I don't think we should assume the reader has tmux installed (because tmux has nothing to do with lsg so far)" | 2026-12-18 18:54 EST | Decision 1: the two reading layouts are a browser or a Neovim split; no lesson names tmux |
| 51 | "this is pretty brittle: it's only easy if I have cloned it exactly to that directory" | 2026-12-18 19:52 EST | Decision 2: the landing page and lesson 01 own setup and use the plugin's copy of the docs graph, so no step depends on where the reader cloned the repository |
| 52 | "what ... does the tutorial have a bug report in it?" | 2026-12-18 19:53 EST | Decision 8: a lesson links a known issue where it affects the screen; reporting a bug is a link from the landing page, never a paragraph in a lesson |
| 53 | "it's fine to mention the lsp somewhere in the book in passing, as a way of helping them know the difference between an lsp and a plugin, but I'm not sure where the right place is." | 2026-12-18 19:33 EST | The term page [lsg/Language-Server](https://codekiln.github.io/logseq-gardener/lsg/Language-Server/) from [PR #1202](https://github.com/codekiln/logseq-gardener/pull/1202) owns it; the landing page's "Why Neovim" and lesson 01 link it at `:Lsg status` |
| 54 | "when the plugin installs, could we just clone it into the plugin dir?" | 2026-12-18 19:02 EST | Decision 3 and lesson 01: the plugin opens its own copy of the docs graph, so the reader clones nothing to read the book |
| 55 | ""the worker's fruit details ... " what? where?" | 2026-12-18 19:38 EST | Decision 6: every step names its target exactly. The page and line were not given, so the author checks the landing page and term pages for this wording when rewriting them |
| 56 | "{{embed [[mise/Task/File/Group]]}} ^^ ideally, this would be rendered the same way it's rendered in Logseq, just in lazyvim." | 2026-12-18 19:41 EST | Lesson 02 teaches the block embed as it works today (Decision 8, no workaround in the book); rendering embeds in Neovim is a plugin request, outside the book |
| 57 | "i asked multiple times for multiple workers on multipel computers to continue merging and continue the tutorial" | 2026-12-19 19:02 EST | Not a book rule: the plan's steps in Risks (plan and lessons 01 to 06 first, then one sub-issue each for lessons 07 to 09) |
| 58 | "I wish there was a guided tutorial for lsg in lazyvim that worked with an external AI agent." | 2026-12-18 06:20 EST | The whole design: Decision 1 and the plan table; `:Lsg tutorial` is [#1200](https://github.com/codekiln/logseq-gardener/issues/1200) |
| 59 | "I think a neovim split might make snese ... but then if you open a buffer ... wouldn't that take you away from it?" | 2026-12-18 18:53 EST | Decision 1: one layout per part; the Neovim split uses `:setlocal winfixbuf` so opening a page does not take the reader away from the lesson |
| 60 | "the audience here is someone who may be new to logseq or new to knoweldge gardening but isn't new to vim, and preferably not new to neovim or lazyvim." | 2026-12-18 19:24 EST | The landing page owns the audience and prerequisites (Decision 1 table); lesson 05 and the term pages carry the Logseq reasons (namespaces sort together on disk, blocks nest, Markdown reads as text) |
| 61 | "Telling a person that the defaults feel sensible is pointless." | 2026-12-18 18:24 EST | Lesson 01 mentions defaults only to ask for feedback on them; rejected phrase (Decision 9) |
| 62 | "do menus as things in the universe "make offerings?" then don't use a verb phrase like "nothing to offer" on a menu." | 2026-12-18 18:49 EST | Rejected phrase "nothing to offer" and the rule in row 30 (Decision 9); lesson 06 says what the menu lists |
| 63 | "it seems like most of this could happen directly in the docs site that's not a clone and then you could have actual links, not fake links that are confusing non-formatted text" | 2026-12-18 19:01 EST | Decisions 3 and 4: the lessons live in the docs graph with real links, so no step asks the reader to copy it |
| 64 | "oh yeah, and if I click on a logseq page link, ... should that open a new buffer? i think that could be pretty cool." | 2026-12-18 19:51 EST | Lesson 02 teaches `gd` on a link, which opens the page in the same window and returns with `Ctrl-o`; opening a link in a new buffer is a plugin question, outside the book |

### 11. One lesson per pull request, merged as it is ready

codekiln asked on 2026-12-19 for "full drafts, fully merged and released", so they can give feedback on released lessons; [.rulesync/rules/priorities.md](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/priorities.md) records that request. Each step below is its own pull request. The worker writing the book opens them in reading order and merges each one once its review threads are closed and CI passes:

1. This plan.
2. The plan page, its ledger and the book's checks: the plan page with its table and ledger, the new rules in `book-style.md`, the priorities rule's pointer to the ledger, and the `docs.py` checks. The landing page lists the lessons by part, with each unwritten lesson marked "planned".
3. Lesson 02, Follow a Link and Come Back, made from Follow Links Between Pages, with a new last step in lesson 01 that opens it. The same pull request renumbers today's lessons 02 and 03 as 05 and 06, so no two lessons share a number, and keeps each old name as an `alias::`. In the renumbered lesson 06, each step that presses `K`, `gd`, `Ctrl-o` or `gr` keeps its keystroke. A link to lesson 02 replaces the sentences that explain `K`, `gd` and `Ctrl-o`. The sentences that explain `gr` stay until lesson 03's pull request replaces them with a link to lesson 03. The landing page marks lessons 05 and 06 "being rewritten" until their own pull requests merge, and `docs.py` reads ownership from the plan page's table, so the renumbered lessons pass its coverage check.
4. Lesson 03, See What Links Here.
5. Lesson 04, Find a Page, a Keymap and a Fold.
6. Lesson 05, Capture and Nest a Thought, rewritten to the new rules.
7. Lesson 06, Link the Things You Keep, rewritten to the new rules.
8. Lesson 07, Tag and Reference Blocks.
9. Lesson 08, Track Tasks.
10. Lesson 09, Remember What You Learn, added by [Issue #1433 · Book lesson: review flashcards in LazyVim, and turn recall questions into cards](https://github.com/codekiln/logseq-gardener/issues/1433).
11. Lesson 10, Tend the Garden.

Each lesson's pull request extends `mise run nvim:first-session` so that it rehearses the new lesson after the lessons before it. The pull request also records its ledger check and refers to [Issue #1199 · Restructure the LazyVim Logseq book](https://github.com/codekiln/logseq-gardener/issues/1199). Lesson 10's pull request closes that issue. The worker tracks lessons 07 to 10 in their rows on the plan page and in this change's tasks, so they get no sub-issues of their own under [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839).

### Logseq parity

These requirements decide how the book is written and checked, not which pages `lsg` knows, offers, shows or publishes, so the page cases in `.rulesync/rules/logseq-parity.md` don't apply. The alias in Decision 3 uses Logseq's ordinary `alias::` property.

## Risks / Trade-offs

- **The released book has gaps until lesson 10 merges.** → The landing page marks each unwritten lesson "planned", and until a lesson is written, the coverage check accepts its row on the plan page as the owner of its keys.
- **Renumbering lessons 02 and 03 as 05 and 06 changes their URLs.** → The pull request that renumbers them lists each old page name under `:lsg/redirects` in `logseq-gardener-docs/logseq/config.edn`, the setting [PR #1276 · redirect old page names listed in config.edn](https://github.com/codekiln/logseq-gardener/pull/1276) added, and adds `--redirect-old-urls` to `mise run docs:site`, so each old URL opens the renumbered lesson. Each lesson also keeps its old name as an `alias::`, so links inside the graph still work.
- **Lesson 10 depends on plugin features that may not exist yet.** → Its row lists only what the plugin supports; the rest goes under "outside the book" with the issue that would add it.
- **The plugin's copy of the docs graph is at the release tag, not `main`.** A reader on an older plugin reads older lessons. → That is intended: the lessons match the installed plugin. The landing page says so.
- **Reading in one window during Navigate hides the instructions when the reader leaves the lesson.** → Each step says everything before the key that leaves the page, and the way back, so the reader never needs the text while away.
- **The rejected-phrase check can block a sentence that uses a phrase well.** → Each entry is a whole phrase codekiln rejected, not a single word, and the list is short.
- **Lessons link pages that will be renamed later.** Pages outside the book, such as `lsg/How-To/Install-with-mise`, keep their current names until the pull request for [Issue #1062 · Rename the docs site's pages to hyphenated names](https://github.com/codekiln/logseq-gardener/issues/1062) renames them. → That pull request also updates the lessons' links, with `lsg rename` once [Issue #1207 · Add lsg rename](https://github.com/codekiln/logseq-gardener/issues/1207) adds that command, and `mise run docs:check` fails on any link it misses.
