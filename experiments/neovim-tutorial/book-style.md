# How LazyVim for Ambitious Developers teaches, and what our tutorials take from it

The model for the `lsg lsp` tutorial series is [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips (2024). The book is free to read online. Phillips teaches one key at a time, in the first person, from their own daily use of LazyVim. Phillips says what to press, describes what the screen does, shows a screenshot of it, and gives a way to remember the key. When a key is awkward or a feature can confuse, Phillips says so and gives the way out.

**Scope:** the book is a guide, not a tutorial. Our tutorials keep the Diataxis tutorial form and take the book's voice and attitude only: first person, personal, candid, the teacher's own habits, light humour about the tools. Keep anything that helps the learner remember a key, such as its mnemonic or, when it has none, where the key comes from. Leave out other explanations, history and asides; they belong in explanation pages.

The analysis below rests on the book's own text and images. Chapters read: the [landing page](https://lazyvim-ambitious-devs.phillips.codes/) and table of contents, [chapter 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/) (installation), [chapter 2](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-2/) (modes), [chapter 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/) (moving around), [chapter 4](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-4/) (opening files), [chapter 5](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-5/) (configuration), [chapter 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/) (editing), [chapter 7](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-7/) (text objects), [chapter 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/) (buffers and layouts), [chapter 10](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-10/) (language servers), [chapter 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/) (go to definition, references and hover, the keys our first lesson teaches), [chapter 15](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-15/) (source control) and [chapter 20](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-20/) (where to go next). codekiln's notes on the book appear in a separate section, as a record of what codekiln found useful.

## How the book proceeds

**The order follows a working day in the editor.** The table of contents runs from installation, modes, moving around and opening files, through configuration, editing, text objects, registers, buffers and windows, to language servers, code navigation, search and replace, source control, AI, debugging and testing. It ends with a long plugin-configuration chapter and "Where To Go Next". Each chapter uses only what earlier chapters taught.

**Setup comes once, at the start, and the book says it is the hard part.** Chapter 1 handles terminal, font, Neovim and LazyVim installation, then marks the end of it: "Ok, you have completed the most difficult section of this book and you're finally ready to start LazyVim!" ([ch. 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/)). Later chapters assume a working editor.

**An idea comes before its keys.** Chapter 2 explains modes before mode keys: "This is the crux of what modal editing means: The behaviour of a given key depends on the current mode." ([ch. 2](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-2/)). Chapter 6 gives a grammar before the verbs: "Verbs come first, so the structure is always `<verb><count><motion>`." ([ch. 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/)). Chapter 9 settles vocabulary before any window key: "I'll stick with the Vim definitions of these words so that you can switch between this book and most Vim documentation" ([ch. 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/)). Each model is short, and the book says where it stops working: section 6.1.1 is titled "A Note on Insert Mode" and opens "Like all models, this one is not perfect."

**New material is framed as an extension of what the reader knows.** "Armed with the navigation keybindings you've already learned and the ability to enter and leave Insert mode at will" ([ch. 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/)). "The verbs are the same verbs you have already learned" ([ch. 7](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-7/)). "you can do this easily using `Control-o`, as we discussed in Chapter 3" ([ch. 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/)).

**Keys come before configuration.** The reader moves around a file and opens files before editing any configuration. Chapter 5 then asks for a new config file and tells the reader to make it with the file tools from chapter 4: "The easiest way to create this file is to open one of the existing config files" ([ch. 5](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-5/)). Each configuration change is the author's own, made to fix something the author met in an earlier chapter, such as giving mini.files an "open in root" key.

**Early steps are one key each; later steps are larger.** Chapter 3 moves through Seek, scrolling, counts, Find, words and line targets in short sections. By chapter 15 the sections are independent and assume more: lazygit gets a short prose section, an install command and a key, and "Lazygit takes a bit of study to get used to." ([ch. 15](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-15/)).

**The book defers detail and says where it will come.** "We'll cover registers in detail in Chapter 8. For now, it is enough to know that `Control-r` followed by the plus key ... will paste text from the Clipboard" ([ch. 2](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-2/)). When a step needs something from a later chapter, it gives a short bulleted recipe and a pointer: "We'll go into this in more detail in the next chapter, but for now, these steps should be sufficient" ([ch. 4](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-4/)).

**Confusion is predicted and answered on the spot.** Phillips names the surprise before it happens and gives the recovery:

- "if you see a message to "Show More" use `G` (i.e. `Shift+g`) to skip to the end" ([ch. 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/))
- "If you miscounted or misguessed and jump too far, don't worry!" ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/))
- "You will inevitably forget the `return` statement at the beginning of a plugins file at some point." ([ch. 5](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-5/))
- "If I press `u` the entire paragraph will be lost. That's ok, though, because I can redo using `Control-r`." ([ch. 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/))
- On language servers, "sometimes it just needs to be given a good kick with `:lsp restart`", and on health checks, "Don't expect to see green check marks across the board; you'll make yourself crazy." ([ch. 10](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-10/))

For a failure Phillips hit, the book tells the story and the workaround: a Cypress folder with its own `tsconfig.json` narrows the file picker, so Phillips presses `<Space>fF` instead ([ch. 4](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-4/)).

**Checking that a tool works is its own step.** Chapter 10 has a section called "Validating Things Installed Cleanly". It uses `<Space>cl`, which "presents a picker of installed LSPs and useful information about whether they are working", then `:LazyHealth`, then `:checkhealth` only if needed ([ch. 10](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-10/)).

**Chapters end with a prose summary and the next topic.** "In this chapter, we learned how to navigate code files using go to definition and references ... In the next chapter, we'll learn all about searching text both in the current file and globally across a project." ([ch. 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/)). The book has no formal exercises. It sometimes asks the reader to practise inline: "Open a largish file in Neovim ... and experiment with moving the cursor" ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). The last chapter asks the reader to reread the book and to keep a cheat sheet: "I recommend handwriting it; it'll stick in your memory longer." ([ch. 20](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-20/)).

## Rhetoric

**Phillips writes as "I", talks to "you", and uses "we" for the book's path.** "I" carries the author's habits and opinions: "`Control-o` is the non-modal control-based keybinding that I use most often. I should honestly bind it to something more accessible, I use it so much." ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). "We" marks what the book covers: "In the next chapter, we'll discuss Vim's core feature" ([ch. 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/)).

**An instruction is a plain imperative, followed by what the reader sees.** "To invoke `flash`, press the `s` key in Normal mode. ... The first thing to notice when you press `s` is that the text fades to a uniform colour and there's a little lightning symbol in the status bar indicating that Flash mode is active" ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). The description names colours, positions and status-bar symbols, so the reader can check their own screen against it. Chapter 15 does the same for git signs: "The left-hand column holds symbols for files that have been staged." ([ch. 15](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-15/)).

**Every key gets a mnemonic, or an admission that there is none.** Mnemonic letters are bold: "**d**own and **u**p", "e**X**tra". When a key has no good reason behind it, Phillips says so: "I have no idea why these keybindings were chosen. There is no mnemonic." ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). "Sorry, but I have no mnemonic to remember `q`. I have a feeling it was just the last available key on the keyboard!" ([ch. 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/)). "Yeah, `K` is a pretty stupid mnemonic to remember, but `H` and `?` were already taken." ([ch. 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/)).

**Phillips states their opinions and their own setup, and lets the reader choose.** "I want to be upfront and honest here: I don't personally use the Snacks Explorer." ([ch. 4](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-4/)). "I don't recommend you make this change; `h` and `l` will work better for most anybody who isn't me." ([ch. 5](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-5/)). "Personally, I have disabled the Bufferline plugin altogether" ([ch. 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/)). The chapter 15 summary leaves the choice open: "Whatever works for you, LazyVim provides the integrations you need."

**Phillips names what is awkward and warns where people slip.** "This completion menu is disturbingly unintuitive to navigate. You're probably going to want to bookmark this section" ([ch. 2](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-2/)). "Have I built enough suspense? Pay attention, because you will forget this." ([ch. 7](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-7/)). On buffers that look like tabs: "The two buffers at the left _are not tabs_. Have I emphasized that too many times?" ([ch. 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/)).

**Humour is light and aimed at the tools.** "You now know as much as I do about `ed`, and trust me, you don't want to know more." ([ch. 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/)). "Deleting marks is probably up there with "how do I quit Vim" for most common queries!" ([ch. 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/)). "Add some nested ssh sessions if you really want to make a mess." ([ch. 15](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-15/)).

**Reasons are short and come from the author's experience.** Phillips explains modal editing through their own repetitive strain injury ([ch. 1](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-1/)) and the arrow-key rule through hand health ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). The next instruction follows the reason closely. Theory stays thin: chapter 10 says what a language server gives the reader and moves on to installing one.

**Examples come from the author's real work.** Phillips fixes a typo in the heading of the section the reader is reading: "I want to fix the typo in the heading of this section, changing `Test` to `Text`." ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)). The text-object examples come from "editing Python code and Svelte components" ([ch. 7](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-7/)).

**Reassurance is brief.** "If that sounds confusing, don't worry." "Your brain and muscle memory will adapt more quickly than you expect" ([ch. 2](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-2/)).

**The book names its own modes** ("Space mode", "Go To mode", "Seek mode", "Unimpaired mode"). Our tutorials use the names LazyVim and Neovim show on screen; see codekiln's note on "Space Mode" below.

## Visuals

**Screenshots show the state the reader should reach.** Each screenshot follows the sentence that tells the reader to press a key, and comes before the next instruction. A short sentence points to it ("On my setup this looks as follows:", "Consider this screenshot:", "Have a look at this screenshot"), and a numbered caption sits below it: "Figure 11. Flash Mode Active", "Figure 28. Operator Pending Menu", "Figure 51. Mark in Sign Column". The text after the image tells the reader what to look at in it: "The first two lines, which are slightly shaded, are providing context, rather than being part of the buffer." ([ch. 11](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-11/)).

**Screenshots cover popups and changes that are hard to describe.** Which-key menus after pressing a prefix key (`z`, `[`, `<Space>w`, `<Space>gh`), mode indicators, picker layouts, highlight labels, git signs in the gutter, a diagnostic overlay, and error messages such as "Figure 84. Diffget Error" ([ch. 15](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-15/)). The same code shown before and after an action gets a pair of screenshots: "Figure 42. Code With No Folds" and "Figure 43. Collapsed Folds" ([ch. 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/)). A plain cursor move gets no screenshot.

**Editing commands are shown in text.** Chapter 6 has no figures or listings at all; each effect is a bullet pairing a command with its result, such as "`dh` to delete the character to the left of the cursor", or a sentence such as "if you type `5ifoo<Escape>`, Neovim will insert `foofoofoofoofoo` for you." ([ch. 6](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-6/)). Chapter 7 adds sample text with the cursor marked by `|`, as in "Listing 19. A Plain Text Paragraph": "There are a hand|ful of" ([ch. 7](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-7/)).

**Text diagrams show motion.** Listing 10 marks where `w` and `W` stop on one line of code ([ch. 3](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-3/)):

```
myObj.methodName('foo', 'bar', 'baz')
-----ww---------w-w--w--ww--w--ww--w---->
------------------------W------W-------->
```

The book has no drawn diagrams; every image is a screenshot.

**Code listings carry a caption and come before their explanation.** "Listing 14. Mini.files Custom Keymaps" follows the instruction to create the file, and the next section walks through the entry's parts ([ch. 5](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-5/)).

**Tables are rare.** Chapter 9 has "Table 1. Closing Buffer Commands", a reference list of related commands ([ch. 9](https://lazyvim-ambitious-devs.phillips.codes/course/chapter-9/)).

**Screenshots are taken in one dark theme, with light versions on the server.** File names follow `images/book/chapter-3/seek-active-dark.png`, and `seek-active-light.png` also exists.

**Keys are written in backticks, with words for modifiers:** `Control-d`, `Shift+4`, `<Space>fc`, `<Enter>`, `:help scrolling`. A shifted key is spelled out the first time: "`G` (i.e. `Shift+g`)".

**The book uses no NOTE or TIP boxes.** Warnings and asides sit in the sentence or in parentheses.

## What codekiln's notes single out

codekiln's notes are in logseq-encode-garden. The book page is [LV4AD](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD.md), with the alias `Person/Dusty Phillips/Book/24/LazyVim for Ambitious Developers`, and it links one page per chapter: [Ch 01](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___01%20Intro%20and%20Install.md), [Ch 02](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___02%20Modal%20Editing.md), [Ch 03](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___03%20Getting%20Around.md), [Ch 04](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___04%20Opening%20Files.md), [Ch 05](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___05%20Plugin%20Basics.md), [Ch 06](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___06%20Basic%20Editing.md) and [Ch 07](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___07%20Objects%20and%20Operator-pending%20Mode.md). The author pages are [Person/Dusty Phillips](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Person___Dusty%20Phillips.md) and [Person/Dusty Phillips/GitHub/dotfiles](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Person___Dusty%20Phillips___GitHub___dotfiles.md). An older copy of the chapter 1 highlights sits in Logseq's recycle folder at `logseq/.recycle/pages_Person___Dusty Phillips___Book___24___LazyVim for Ambitious Developers.md`.

- **Editing configuration inside LazyVim.** "I really appreciate how Dusty Phillips assumes we are going to edit these files in LazyVim when giving these instructions" (Ch 05 notes).
- **Candour about pain points.** On LazyVim keeping plugins from conflicting: "I'm heartened to hear this pain-point acknowledged" (Ch 01 notes).
- **Reasons from experience and history.** "I never thought about modal editing as a way to prevent RSI before" and "Wow, I didn't know the ed -> sed history. Cool." (Ch 01 notes).
- **Mnemonics.** codekiln turned them into flashcards, one card per key family. codekiln's journal for [2026-09-11](https://github.com/codekiln/logseq-encode-garden/blob/main/journals/2026_09_11.md) says codekiln wants keyboard shortcuts modelled in Logseq to help build a memory palace.
- **Screenshots.** Reading away from the computer: "It's a bit difficult for me to imagine the interface here, reading this away from my computer" (Ch 04 notes). Where a screenshot was missing from codekiln's copy, codekiln could not tell whether their editor matched: "I'm unsure whether my LazyVim is actually allowing me to do the fuzzy search."
- **Invented mode names confused codekiln.** "I still get distracted by the term Space Mode, thinking it has to do with outer space" (Ch 05 notes).

### How codekiln organised the notes, and what that means for our keys

codekiln keeps one page per chapter, one child page per section, and under each section one flashcard page per group of related keys. For example, [LV4AD/Ch/03 Getting Around/08 Jump History](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___03%20Getting%20Around___08%20Jump%20History.md) embeds [Jump List Back and Forward](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD___Ch___03%20Getting%20Around___08%20Jump%20History___Jump%20List%20Back%20and%20Forward.md), which reads:

> What Keyshort jumps back to where you came from in the jump list, and what jumps forward again?
>
> `<C-o>` — **o**lder position ("go to the place I jumped from")
> `<C-i>` — opposite of `<C-o>`; steps forward through jump history

Each card asks what key does a task, and answers with the key, its mnemonic and a one-line reminder of what it does. Keys that belong together share a card: `Ctrl-o` with `Ctrl-i`, `zt` with `zb` and `zz`, lowercase root keys with uppercase cwd keys. The chapter page quotes the book's paragraph and embeds the card right under it, so the card stays tied to the passage that taught it.

For our tutorials, this structure suggests:

- **Teach keys in pairs or small families when they belong together.** Introduce `Ctrl-o` and `Ctrl-i` in the same step, as the draft lesson already does.
- **Make each key's first appearance answer a task question.** The step should let the learner say "to read a page without leaving, press `K`". A sentence that starts from the task ("To read a page without leaving this one, press `K`") gives the card its question directly.
- **Keep the mnemonic and the one-line effect next to the key.** These are the parts codekiln copied onto every card.
- **Give a lesson's keys their own pages that the lesson embeds.** In the docs garden, a page such as `lsg/Keyshort/LazyVim/Follow a Link` could contain the key, its mnemonic and what it does, and the tutorial step could embed it. The "What You've Learned" section could then embed the same pages, giving the learner a review list that links back to the steps. This is a proposal; the docs garden has no such pages yet.

## Style guide for our tutorials

These rules apply inside the page shape from [Logseq/Entity/Diataxis/Tutorial](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Entity___Diataxis___Tutorial.md). Each example rewrites a passage of [lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back](../../logseq-gardener-docs/pages/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___02-Follow-a-Link-and-Come-Back.md).

### Help the reader learn knowledge gardening; the keymaps are the means

The book helps a reader learn knowledge gardening in Logseq's format, using logseq-gardener in LazyVim. The reader knows Vim, and ideally Neovim or LazyVim, but may be new to Logseq or to keeping a knowledge garden. codekiln set this goal on 2026-12-18 in [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201): learning logseq-gardener's keymaps is a means to that end, not the goal.

Build each lesson around a gardening practice, one thing people do in a garden, such as capturing a thought in today's journal, nesting one thought under another, or linking a page and following the link, and show the keymaps that do it in LazyVim. Name the practice in the lesson's title and learning goals, and introduce each keymap when the practice needs it. The book's landing page opens with what logseq-gardener is, why Logseq is worth keeping a garden in, why that matters to the reader and why Neovim makes it possible, so every lesson can build on those reasons.

### Start in the reader's own LazyVim and graph; put the practice copy in a collapsed block

The main path of every lesson runs in the reader's everyday LazyVim, with `lsg`'s plugin installed, and in their own Logseq graph, because that is where the book's first reader, codekiln, works every day. A path for other readers, such as a practice copy of the documentation graph, is optional and comes after the main path. Put it in a block with `collapsed:: true`, open it with the reason a reader would choose it, and end it with the command that deletes it. `mise run docs:check` fails when a Neovim tutorial names the practice copy (`lsg-practice`, `NVIM_APPNAME`, `lsg-lazyvim` or `git worktree`) outside a collapsed block.

When a step depends on what the reader's graph contains, say what to do both when it is empty and when it already has content, such as a journal that already has blocks or a page name the graph already uses.

### Open each lesson with an Introduction that says why the practice matters

Head a lesson's opening section "Introduction". Its first block is one sentence that says why the lesson's practice matters to a person who keeps a knowledge garden, such as lesson 03's "At the heart of every knowledge garden is a rich set of links between pages." The blocks after it say what the reader will do or make in the lesson, and may add the author's own reason for the habit. Claim only what the lesson's steps show.

codekiln wrote lesson 03's opening this way by hand on 2026-12-20, in place of the heading "What You'll Create", which fit no Navigate lesson because the reader makes nothing in one. `mise run docs:check` fails when a lesson's first section has another heading or no block under it; whether the sentence gives a reason is for the writer and the reviewer to judge.

### Write learning goals that make the reader want the lesson

Each learning goal names something the reader will be able to do in their own garden and why they'd want it, in plain words, speaking to the reader as "you". Leave out the mechanics: keys, files, commands and the language server belong in the steps. Read the goals aloud before you commit; a goal that sounds like a list of parts needs rewriting.

Before: "You'll read a page, follow its link, list what links to it, and return."

After: "You'll peek at a linked page without losing your place, jump into it, and see every page that mentions it."

### Say where every key, command and behaviour comes from

The first time a lesson uses a key, command or behaviour, put its source in parentheses right after it: `A` (Vim), `:checkhealth` (Neovim), `gd` (LazyVim), `<Space>sk` (LazyVim, snacks.nvim), `<Space>snl` (LazyVim, Noice), `:Lazy clean` (LazyVim, lazy.nvim), `\jj` (logseq-gardener). A reader who knows where a key comes from knows where to read more about it and whether it works outside a graph. Check the source before you label a key: LazyVim defines `gd`, `gr` and `K` in `lua/lazyvim/plugins/lsp/init.lua`, and `<Space>sk` in its snacks.nvim picker extra.

Don't explain standard Vim keys such as `A`, `o`, `G` or `Ctrl-o`. The lessons list Vim editing as a prerequisite and link [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) for learning it.

### Use the reader's words

- Say "keymap" for a key or key sequence that runs an action, as LazyVim does, and introduce it with an example the first time a lesson uses it.
- Say "save", not "write". Vim's word "write" appears only to explain the `w` in `:w` and `:wall`, labelled as Vim's.
- Name the language server only where the reader has to act on it, such as when it isn't running. Elsewhere, say what the reader gets.
- Say "block" for a bullet of a Logseq outline, not "note".
- Give each Logseq or LazyVim term its own page in the docs graph, such as [lsg/Block](../../logseq-gardener-docs/pages/lsg___Block.md) or [lsg/Local-Leader](../../logseq-gardener-docs/pages/lsg___Local-Leader.md), and link the term to its page the first time a lesson uses it.

### Say where the reader reads the lesson

The book's landing page recommends reading a lesson in a LazyVim split with `:setlocal winfixbuf`, beside the page the reader edits, and doing the steps from the page's window. A browser beside the terminal is the alternative, and lesson 01 has to be read that way. The book needs no tmux. Later lessons' "Where you are" blocks describe the page's window.

### Write each step so it stands on its own

Each step is one action and what the reader sees after it. Refer to nothing by its position on the page or the site, such as "the page above" or "the box on the right", so we can copy the lessons into a Neovim `:Tutor` file later, as [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg, and find it from :help lsg](https://github.com/codekiln/logseq-gardener/issues/1197) proposes.

### Say where the reader is before the first step

Open each lesson's Steps section with a "Where you are" block: the folder, the program (such as Neovim in their graph), the page that's open and what's on screen, with a small drawing or a quoted excerpt where that helps. Give a way back when the screen doesn't match, such as the command that opens the right page. `mise run docs:check` fails when a Neovim tutorial's Steps section opens with anything else.

### Name the mode when the next key needs a different one

When a step leaves the reader in one mode and the next key works only in another, name the mode and the key that gets there: "Press `Esc` to go back to Normal mode, then press `K`." The "Where you are" block names the mode the lesson starts in and how to get to it.

### Say what to keep, and where the cursor goes

When a later step uses something the reader makes, say so as they make it: "Keep this link; you'll preview its page in step 3." When a step needs the cursor in a particular place, show the line as it appears on the page with `^` under the cursor position. Give a one-line way to recreate the thing if the reader no longer has it. On the main path, the thing must work in the reader's own graph, so let the reader pick a page they know and use the practice graph's page as the example.

### Give every sentence a subject that can do its verb

A menu, window, page, file or server doesn't know, offer, say, ask or want. Write what the reader sees, or what a named program does: "The completion menu shows no entries", not "The menu has nothing to offer". This follows codekiln's rule [Give every sentence a subject that can do its verb](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Give%20every%20sentence%20a%20subject%20that%20can%20do%20its%20verb.md).

When a sentence points back to something earlier, such as "the nested block", name the thing itself or quote it: "the line `- Nest this under it`".

### Hide each recall answer until the reader asks for it

Under "Answer from memory", write each question as a flashcard: a block ending in `? #card`, with `collapsed:: true` under its first line and the answer in the blocks under it. An answer the reader can see next to the question can't test their memory, and a card lets the reader review the question later with Logseq's flashcards. `mise run docs:check` fails when a Neovim tutorial's recall question isn't such a card.

### Say what to press, then what the screen does

Give the key, then describe the screen in terms the learner can match: where a window opens, what colour or text appears, what the status line shows. Put the screenshot right after that description.

Before:

> Now type `:LspInfo` and press Enter. You're looking for `logseq_gardener` among the active clients, with your practice copy's `logseq-gardener-docs` folder as its root directory. If you see it, you're set. Press `q` to close the report.

After:

> Now press `<Space>cl`. A window opens with a report on the language servers attached to this file. Find the line that says `logseq_gardener`. Just below it, the root directory should be your practice copy's `logseq-gardener-docs` folder.
>
> ![LSP report with the logseq_gardener client and its root directory](../assets/tutorial-neovim-lspinfo.png)
>
> If you see that, the server is reading your garden. Press `q` to close the report.

### Give each key a way to remember it, or say it has none

A mnemonic goes right after the key's first use, with the letter in bold. This applies to the keymaps the book introduces from LazyVim and logseq-gardener; standard Vim keys get no explanation, as the rule above says. When the key has no sensible reason, say so in one sentence; the learner stops looking for one.

Before:

> Find the heading `Get started`. Put your cursor anywhere inside `[[lsg/How-To/Install-with-mise]]` and press `K`.

After:

> Find the heading `Get started`. Put your cursor anywhere inside `[[lsg/How-To/Install-with-mise]]` and press `K` (that's `Shift+k`). There's no good mnemonic for `K`; it's the key Vim has always used to look up the word under the cursor, and in a garden the word under the cursor is a page.

Before:

> Keep your cursor on that same link and press `gd`.

After:

> Keep your cursor on that same link and press `gd`, for **g**o to **d**efinition. In code it jumps to where a function is defined. In a garden, a page link is defined by its page.

### Share your own habit and the reason for it

Speak as the teacher in the room. Say which key you use most and why, briefly. Keep the reason to what you do and what it saves you.

Before:

> This is the habit I most want you to take away: follow links as deep as you like, and trust `Ctrl-o` to bring you home.

After:

> `Ctrl-o` is the key I press most in a garden. I follow any link that looks interesting, because I know `Ctrl-o` takes me back to where I was reading, one jump at a time.

### Name the likely problem, what it looks like, and the fix

When a step can fail, describe what the learner will see when it fails and what to do. Put it in the step where it happens.

Before:

> Take a look at the folder `logseq/` here, with `config.edn` inside it. That file is how the language server knows it's in a Logseq garden. If you ever open a page and nothing in this lesson works, check that you started Neovim inside a folder like this one.

After:

> Take a look at the folder `logseq/` here, with `config.edn` inside it. That file tells the language server it's in a Logseq garden. If `K` later says there's no information under the cursor, or `gd` does nothing, quit Neovim, `cd` into the folder that contains `logseq/`, and open the page again.

### Point out the detail on screen that the learner would miss

Use "Look at" or "Notice" for a detail the learner needs later. Pair a detail that is hard to describe with a screenshot.

Before:

> Back in `lsg.md`, look under `Get started` for the line `{{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}`. Under it, Neovim shows the block it embeds. The file contains only the id; the server fills in the block so you can read it in place.

After:

> Back in `lsg.md`, look under `Get started` for the line `{{embed ((23ecf0c0-bef8-45bf-8fa8-26a273de5901))}}`. Under it, each line of the embedded block sits behind a heavy bar `┃`.
>
> ![An embed line in lsg.md with the embedded block's lines drawn under it behind a heavy bar](../assets/tutorial-neovim-embed-lines.png)
>
> logseq-gardener draws those lines; the file contains only the id. Put the cursor on the `{{embed` line and press `j`: the cursor skips the lines behind the bar, because they aren't part of the file.

### Use a key from an earlier lesson by name, with a link

When a lesson relies on a key taught before, name the key and link the lesson that taught it. One clause is enough.

Before (a sentence a later lesson might write):

> Go back to where you were.

After:

> Press `Ctrl-o` to go back, as you did in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]].

### Give a short recipe for anything the lesson doesn't teach yet

When a step needs something taught later, give the minimum commands and a link to where it is explained. Keep the explanation for that later page.

Before:

> Neovim with `lsg lsp` set up, as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows. I'll give you LazyVim's keys; the how-to has the plain Neovim ones if you need them.

After: this passage already follows the rule. Keep it.

### End with a short prose summary and the next lesson's topic

Close the lesson the way a teacher closes a session: what you can now do, something to practise, and what next time covers. Name the next lesson's subject so "the next lesson" means something.

Before:

> Keep your practice copy; we'll use it in the next lesson. When you're finished with it, remove it from your clone with `git worktree remove ../lsg-practice`.

After:

> You can now move through a garden by its links. In the next lesson, we'll find every page that links to the one you're reading.

### Write keys the same way every time

- Keys in backticks: `K`, `gd`, `Ctrl-o`, `<Space>cl`, `:LspInfo`.
- Spell out a shifted letter the first time: `K` (that's `Shift+k`).
- Use the names Neovim and LazyVim show on screen for windows and menus. Leave modes and features unnamed when the screen gives them no name.

### Write a page of the graph as a link

Write a page of the docs graph as `[[Page]]`, so the reader can follow it with `gd` in Neovim and click it on the site. Keep code formatting for what the reader types, for keys, and for a file path in a step about the file on disk. codekiln, on a page named in backticks: "the tutorial needs to lean into logseq more, not describe it with backticks." `mise run docs:check` fails when a Neovim tutorial puts a page name of the graph in backticks outside a code block.

### Link the source of every claim about an editor

When a sentence says how Vim, Neovim, LazyVim or one of LazyVim's plugins behaves, or where a key comes from, link the documentation that says so: Vim's or Neovim's help, [LazyVim's keymap list](https://www.lazyvim.org/keymaps), or the plugin's own documentation. Cut a claim you can't find a source for.

Before:

> `K` has no mnemonic; in LazyVim it shows what the thing under the cursor is.

After:

> `K` comes from Vim, where it looks up the word under the cursor ([`:help K`](https://vimhelp.org/various.txt.html#K)); Neovim maps it to the language server's hover ([`K-lsp-default`](https://neovim.io/doc/user/lsp.html#K-lsp-default)), which in a garden shows the page a link names.

Logseq is an editor too. When a sentence says how Logseq behaves, link [Logseq's documentation](https://docs.logseq.com/), which describes the 0.10.x app: open the page and check that it covers the claim, because some of its pages are empty stubs, such as Tags and Namespaces. When the documentation doesn't cover the claim, link Logseq's code at the `0.10.15` tag instead, as [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/logseq-parity.md) does for requirements, with link text such as "Logseq 0.10.15's code for renaming a page". Never link Logseq's code on `master`, where a line number points at different code after each commit.

In each lesson, link Logseq's documentation for the lesson's practice, such as tasks or flashcards, in the Introduction, where the lesson first names the practice. A reader who knows Logseq Desktop can then compare, and a reader new to Logseq can see the practice in the app. Write the link text as "Logseq's documentation on tasks", so the reader knows where the link goes before following it.

`mise run docs:check` fails when a lesson's Introduction links neither Logseq's documentation nor Logseq's code at `0.10.15`, and when a lesson links Logseq's code at any other version.

### Quote the exact text the cursor goes on

Name the target of a step by quoting the text the cursor goes on, and say where it is on the page. "The same link", "that page" and "the nested block" make the reader search for what you meant.

Before:

> Keep your cursor on the same link and press `gd`.

After:

> Keep your cursor inside `[[lsg/How-To/Install-with-mise]]`, under the heading Get Started, and press `gd`.

### Bring the reader back from every detour

A step that sends the reader to another page says, in the same step, what to look at there and how to come back, usually `Ctrl-o`. The next step starts on the line the reader left from.

### Start each lesson where the last one ended

A lesson's "Where you are" is the state the previous lesson ends in: the same program, page and mode. A Navigate lesson ends with the cursor on the link to the next lesson, and its last step is `gd`. [Plan for the LazyVim Logseq Book](https://codekiln.github.io/logseq-gardener/lsg/LazyVim-Logseq-Book-Plan/) says which lesson covers each keymap and command. A later lesson that uses a keymap or command names it and links the lesson that covers it. `mise run docs:check` fails when a keymap or `:Lsg` command of the plugin has no lesson, or has two.

### Make the text match the screen

Describe only what the screen shows when `mise run nvim:first-session` plays the step in LazyVim. When a known bug can change the screen, say what the reader may see instead and what to do, and link the issue.

### Fit every drawing in a half-width window

The reader reads a lesson in a LazyVim window half as wide as the screen, often beside the page they edit, with about 86 columns for text. A drawing in a code block that is wider than that wraps, its boxes fall apart, and the text inside them is lost. codekiln, reading lesson 04's drawing of the Keymaps picker that way: "hard to read."

- When the reader has the real screen in front of them at that step, such as an open picker, leave the drawing out and say in a sentence or two what to look for on it: "The first row of the list is the keymap `\u`, Unlinked references."
- Keep a drawing only when it shows something the reader can't see yet, such as the reading layout before they set it up. Make each line of the drawing fit in 80 columns, the width `gqq` wraps a block to in a graph. Count the outline indent in front of the line too, with each tab as 2 columns, LazyVim's `tabstop`.
- A long line of plain text, such as a command or a block's text, can wrap; its meaning survives.

`mise run docs:check` fails when a line of a drawing in a Neovim tutorial's code block is wider than 80 columns. The check counts a line as part of a drawing when the line holds a box-drawing character, an arrow or a geometric shape, or lines up words in columns with three or more spaces. It ignores the `│` indent guides at the start of a line, which LazyVim draws for a nested block.

### Check new text against the feedback ledger

The book plan page keeps a ledger of every comment codekiln has made on the book, with the lesson or rule that answers it. Before a book pull request merges, read each entry against the new text and record the check in the pull request, so a problem codekiln flagged once doesn't come back.

### Keep the words codekiln wrote by hand

When codekiln has written or rewritten a passage of the book by hand, keep codekiln's wording. Fix only typos and the capitalization of a product's name, such as `Neovim`, and add a link where the passage names a page of the graph without one. Keep codekiln's page links as they wrote them. Propose any other change in the pull request description, and leave the passage as codekiln wrote it.

To find codekiln's passages, run `git log --format='%h %s' origin/main -- <page>`: on main, a commit whose subject has no pull request number is one codekiln pushed by hand. Then `git blame origin/main -- <page>` shows which lines are still theirs.

### Keep the book's opening short, and link the case for a tool

Put a long case for a tool, such as why Logseq's format is worth using, on an explanation page, and leave one sentence in the book that links it. A lesson's Introduction still says why its practice matters, and the landing page keeps the reasons codekiln wrote there. codekiln moved the landing page's "Taxonomies for Knowledge" and "Files are ownership" to [[Logseq/Awesome]] and left "See [[Logseq/Awesome]] for a more extended description of what makes Logseq appealing." Lesson 7 on [lsg/Ref/Hand-Edit-Lessons](https://codekiln.github.io/logseq-gardener/lsg/Ref/Hand-Edit-Lessons/) has the pair, and [Write docs pages the way codekiln edits them](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/docs-garden-voice.md) has the lessons for every page of the docs.

### Show the structure an example illustrates

When an example stands for a structure, such as blocks nested under blocks, make the structure visible in the example itself. codekiln added `##` and `###` headings to the Apple example, so its indent levels visibly mirror the heading levels (lesson 11 on [lsg/Ref/Hand-Edit-Lessons](https://codekiln.github.io/logseq-gardener/lsg/Ref/Hand-Edit-Lessons/)).

### Say it literally

Write what the reader can do or will see, not an image of it. A figure of speech such as "find your way around", "lose your place" or "at a glance" asks the reader to picture something first and then work out what it stands for, and a garden often has no part that matches the picture. codekiln, on lesson 04's "a garden too big to read from the top": "what does it mean to read a garden 'from the top?'" [Communication style](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/communication-style.md) says the same about metaphors in all project prose.

- Before: "You can find your way around a garden too big to read from the top."
- After: "You can find a page, a keymap or a line in a garden with more pages than you could ever scroll through."

The list below holds the figures of speech the book has used, so `mise run docs:check` keeps them out.

### Phrases codekiln rejected

`mise run docs:check` fails when a Neovim tutorial contains one of these phrases, and prints its rewrite rule. Each line is a phrase codekiln rejected word for word, or a phrase of the same kind that an agent found in the book when it answered codekiln; add a phrase here when codekiln rejects one, and add the others of its kind you find in the lessons.

- "Make a LazyVim that reads its own folders": say what the reader gets and in which LazyVim, such as "Install lsg in the LazyVim you use every day".
- "Start Neovim once to install everything": say what installs and what the reader sees while it does.
- "The indent is a tab, as Logseq writes it": link [[lsg/Logseq-Markdown]], which says how Logseq indents blocks, and say which key to press.
- "nothing to offer": a menu offers nothing; say what the menu lists, or that it is empty.
- "the defaults feel sensible": telling the reader a default feels sensible tells them nothing; ask for feedback on a default, or leave it out.
- "the same link": quote the link the cursor goes on.
- "the nested block": quote the text of the block.
- "read from the top": a garden has no first page to read from; say what the reader can find or do, such as "find a page in a garden with more pages than you could ever scroll through".
- "find your way": say what the reader finds or opens, such as a page by its name; see Say it literally.
- "losing your place": say what stays where it was, such as the page you're reading and the cursor on it; see Say it literally.
- "lose your place": say what stays where it was, such as the page you're reading and the cursor on it; see Say it literally.
- "at a glance": say what shows the reader the answer, such as which command; see Say it literally.
- "slips your mind": write "forget"; see Say it literally.
- "in your head": say what the reader does, such as answer without looking; see Say it literally.

### Keep humour to the tools

A light remark about an odd key or a strange file name is welcome. Aim it at the software, and keep it occasional.

Before:

> Look at the file name for a second: the garden writes each `/` of a page title as `___`. You'll see that pattern everywhere.

After:

> Look at the file name for a second: the garden writes each `/` of a page title as `___`. It looks odd, but file names can't contain `/`, and you'll be reading `___` everywhere from now on.

## Visuals for the draft lesson

Store each image in `logseq-gardener-docs/assets/` with a `tutorial-neovim-` prefix and link it as `![alt](../assets/name.png)`. Place each image right after the sentence that describes it, before the next instruction. Logseq Markdown has no figure captions, so the alt text and the sentence before the image do the captioning.

| Step | Image | What it shows |
| --- | --- | --- |
| 1. Make a practice copy | Text listing in a code block, no image | The practice folder with `logseq/config.edn`, `pages/` and `assets/`, so the learner knows what "a folder like this one" looks like. Produce it with `ls` or `tree -L 2` output pasted as text. |
| 2. Open the home page and check the server | `tutorial-neovim-lspinfo.png` | The LSP report with the `logseq_gardener` client line and the root directory line visible. Crop to those lines. |
| 3. Read a page in a hover window | `tutorial-neovim-hover.png` | `lsg.md` with the cursor on `[[lsg/How-To/Install-with-mise]]` and the hover window open, showing the title, the count of linking places and the first lines. |
| 4. Follow a link | `tutorial-neovim-gd-landing.png` | The install page after `gd`, with the file name `lsg___How-To___Install-with-mise.md` visible in the window's title or status line, and the `see-also::` line visible at the top. |
| 5. Find your way back | `tutorial-neovim-jump-path.svg` | A diagram of the path taken: `lsg.md` → Install with mise → Install a Release Archive, with `gd` arrows forward, `Ctrl-o` arrows back and `Ctrl-i` arrows forward again. A text listing in the style of the book's Listing 10 works too. |
| 6. Follow an embedded block | `tutorial-neovim-embed-lines.png` | The `{{embed ((…))}}` line with the embedded block's lines drawn under it behind the heavy bar `┃`. |
| 6. Follow an embedded block | `tutorial-neovim-embed-landing.png` | The install page after `gd` on the id, with the cursor on the block that carries `id:: 23ecf0c0-…`. |

### How to produce them

**Screenshots of nvim in tmux.** Open the practice copy in a tmux pane of fixed size (for example `tmux resize-pane -x 100 -y 30`) using LazyVim's default colour scheme, so every image has the same width and colours. Drive the keys with `tmux send-keys`, then capture the pane:

```sh
tmux capture-pane -e -p -t <pane> > step3.ansi
```

`-e` keeps the colours. Convert the ANSI capture to PNG or SVG with [charmbracelet/freeze](https://github.com/charmbracelet/freeze) (`freeze step3.ansi -o tutorial-neovim-hover.png`). A floating window such as the hover or the LSP report appears in the capture because tmux sees the whole screen Neovim draws.

**Scripted screenshots for repeatability.** [charmbracelet/vhs](https://github.com/charmbracelet/vhs) runs a tape file that types the keys and saves a `Screenshot` at each step. A tape per lesson lets us regenerate every image after a release changes what the hover or report shows. Neither freeze nor vhs is installed on this machine yet; both install through mise.

**Window screenshots as a fallback.** On macOS, `screencapture -l <window-id>` captures the Ghostty window directly. The result depends on the window size and font, so it is harder to keep consistent across a series.

**Diagrams as SVG.** Hand-write the jump-path diagram as a small SVG with text labels for page names and keys, and colours defined with `currentColor` so it reads on the published site's light and dark backgrounds. For a motion along one line, a fenced text listing like the book's Listing 10 needs no tooling.

**Light and dark variants.** The book keeps `-dark` and `-light` versions of each screenshot. Start with dark captures only. Add light versions if the published site gains a theme switch that can choose between them.
