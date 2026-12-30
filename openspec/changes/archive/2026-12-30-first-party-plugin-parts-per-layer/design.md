## Context

**The comparison behind the proposal.** The [Plugin System Analysis](https://codekiln.github.io/logseq-gardener/lsg/Plugin-System-Analysis/) compared how a plugin changes Logseq 0.10.15, Obsidian, and Neovim with LazyVim:

- In Logseq, each person turns plugins on in their own app. A graph shares only a look, through `logseq/custom.css`.
- In Obsidian, plugins and their settings live in the vault's configuration folder, so they travel with the vault.
- In LazyVim, every choice lives in the person's Neovim configuration, as lazy.nvim specs and their `opts`.

The analysis split choices into two kinds. How one person likes to see a garden, such as finished tasks without a line through them, belongs in that person's settings for the view that draws it ([Issue #1310](https://github.com/codekiln/logseq-gardener/issues/1310) did this for Neovim). What a garden means, such as which property holds a page's stage, belongs in the garden, where everyone who opens it shares it. It recommended keeping `:lsg/plugins` in `logseq/config.edn` as the one switch for what a garden means, and adding code to each plugin for each layer of `lsg` that needs it. A layer here is a part of `lsg` that a plugin can change: the published site, the language server or the Neovim plugin. This change plans that recommendation, as [Issue #1312 · Plan one plugin id with a part for each lsg layer](https://github.com/codekiln/logseq-gardener/issues/1312) asks.

**What exists.** `:lsg/plugins` turns on the first-party plugins `ableton-set`, `page-maturity`, `podcast-episode` and `sequence-header`, in `lsg publish` only (`openspec/specs/first-party-plugins`). Each plugin is a variant of the `FirstParty` enum in the SDK, which holds its manifest, browser module and build step. `lsg lsp` already reads other keys of `logseq/config.edn`, such as `:hidden` and `:favorites`, and reads the file again when it changes on disk. The Neovim plugin learns about the garden from the server, for example the page title on the top line comes from the `lsg.namespace` command. Third-party code reaches only the published site, through `lsg publish --plugin`.

**Who is affected.** A person who keeps a garden with `lsg` and turns on a first-party plugin. With no `:lsg/plugins` key, nothing changes in any layer, so `lsg` keeps Logseq 0.10.15's behaviour by default, as [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) asks.

## Goals / Non-Goals

**Goals:**

- One entry in `:lsg/plugins` turns on a plugin in the published site, the language server and the Neovim plugin together.
- A plugin's server part adds to the answers `lsg lsp` sends every editor, so the meaning of syntax stays decided in one place.
- The Neovim plugin follows the garden's list without the person editing their LazyVim configuration.
- `page-maturity` shows the design working end to end in every layer.

**Non-Goals:**

- Third-party code in the language server or the Neovim plugin, such as WebAssembly server parts. The analysis leaves this open, and no plugin needs it yet.
- A per-person `lsg` settings file that Neovim, the site and the live view all read. The analysis leaves this open as well.
- A part for the live web view of [Issue #1313](https://github.com/codekiln/logseq-gardener/issues/1313). Its plugins will load the browser modules the site already loads.

## Decisions

### 1. One switch, `:lsg/plugins`, for every layer

The server reads the same key with the same rules the publisher uses (`parse_first_party` in `garden_settings.rs`), and the Neovim plugin learns the result from the server. The server reads the key again when `logseq/config.edn` is saved, as it does for the file's other keys, and not on each edit to the unsaved buffer, so a half-typed name raises no warning. A person who adds `:page-maturity` once gets the site label, the editor's completion and the top-line stage together, and removing it turns all of them off.

The close alternative was a second list in `require("lsg").setup({ plugins = … })`. It would let a person turn a plugin's Neovim part on without changing the garden, but they would keep two lists in step, and a garden shared with someone else would behave differently for each of them. One key is one interface for every layer, per [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md), and adds no new setting, per [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md). A personal display preference stays a `setup()` option, as the analysis decided.

### 2. Each variant of `FirstParty` names its parts

`FirstParty` gains a method that says which parts a plugin has: site, server and Neovim. Code that runs a part matches on the variant, so a plugin can't be turned on in one layer under a name another layer doesn't know, and adding a variant makes the compiler point at every layer that has to decide what the plugin does there, per [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md).

A plugin with no part in a layer is skipped there. `sequence-header`, `podcast-episode` and `ableton-set` keep only their site parts in this change.

### 3. A server part only adds

A server part is Rust compiled into `lsg lsp`. It receives the document and the garden as the server has them, and returns extra completion items, hover sections and diagnostics, and may answer commands of its own named `lsg.<id in camel case>`, such as `lsg.pageMaturity`. The server adds a part's items, sections and diagnostics after its own. A part's completion item whose label the server already offers is left out, so the menu lists each value once. A part can't change or remove the server's own results, and can't see another part's results.

This rule keeps a garden with no plugins on today's answers, and keeps two plugins from breaking each other, per [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md): "modules stay out of each other's settings, so adding one can't silently break another." A plugin that needs to change Logseq's own meaning of something, rather than add to it, would need a new decision then.

Only completion, hover, diagnostics and commands get a hook, because `page-maturity` needs them. Semantic tokens, which the issue also names, get a hook when a plugin needs one; that hook will have to merge a part's tokens by position, with the server's token kept where the two overlap, because LSP encodes tokens in position order. Rename, definition, references and code actions also wait for a plugin that needs them, per [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md).

### 4. The server tells Neovim with a `lsg/plugins` notification

After `initialized`, and each time a change to `logseq/config.edn` changes the list, the server sends the notification `lsg/plugins` with each turned-on plugin, in id order, and the parts it has. The Neovim plugin keeps the list for each `logseq_gardener` client, turns each Neovim part on or off for that client's buffers, and shows the whole list in `:checkhealth lsg`. When the list changes, the server also publishes diagnostics again for the open documents, so a part's hints appear or clear.

A server-to-client notification follows the server's existing habit of telling the client when something changed, as it does with `workspace/semanticTokens/refresh` and `workspace/inlayHint/refresh` when the garden changes, per [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md). Putting the list in the `initialize` result as well was considered, but the client would then read the same fact from two places, and a change after startup needs the notification anyway. A request from the client was the other option. It would need the client to know when to ask again, which only the server knows.

### 5. A Neovim part is a Lua module inside the `lsg` plugin, not its own lazy.nvim spec

The issue suggested a lazy.nvim spec as the Neovim part. lazy.nvim reads specs once, when Neovim starts and before any garden is open, so a spec can't follow the garden's `config.edn`, and two gardens open in one Neovim could want different lists. Each Neovim part is instead a module `lua/lsg/plugins/<id>.lua` with `attach(bufnr, client)` and `detach(bufnr)`, shipped with the plugin the person already installed. The person adds nothing to their configuration, as [goals.md](../../../.claude/rules/goals.md) asks: "Installing `lsg` in Neovim should take a few lines."

A part that needs another Neovim plugin, such as a media player for `podcast-episode`, adds an `optional = true` spec to `lazy.lua`, as `lsg` already does for blink.cmp and nvim-lint. The spec then only changes that plugin's `opts`, and the part still turns on from the notification.

### 6. An entry the server can't use turns off only that entry

When `:lsg/plugins` isn't a vector, or holds an entry that isn't a keyword, names a plugin this `lsg` doesn't ship or repeats one, the publisher stops, because it is about to write files. The language server keeps running: it turns on the entries it can use and sends one `window/showMessage` warning for each save of the file that leaves a problem, naming every bad entry in the words the publisher uses. When the value isn't a vector, no plugin is on. Today `parse_first_party` stops at the first bad entry, so the implementation splits it into a check that collects every problem: the publisher stops on the first, and the server reports them all.

Stopping would leave a person without completion, hover and diagnostics for every page because of one typo, which they would then fix in an editor that has lost its help. A warning tells them what's wrong where they are working. No principle in codekiln's garden covers whether an interactive tool should keep working on part of a bad setting or refuse the whole of it; the PR records this gap.

### 7. `:checkhealth lsg` lists the plugins

`health.lua` adds a section that lists, for each attached garden, the plugins `:lsg/plugins` turns on and which of their parts are running in Neovim. A person who wonders why the top line shows a stage can find the reason without reading the server's log, per [My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md).

### 8. `page-maturity` is the first plugin with a part in every layer

The issue asks the design to choose a plugin that needs more than one layer. `page-maturity` is the smallest one whose syntax an editor can help with: one property, three values. Its server part completes `seedling`, `budding` and `evergreen` after `maturity::` on a page's first property block, adds hover text that matches the site label's description, and adds a hint when the site would show no label, such as for `maturity:: ripe`. Its Neovim part adds the stage after the page title on the top line that `lsg` draws, as `Title · Budding`, from the server command `lsg.pageMaturity`, so Neovim never decides what the property means. The top line follows the title's own timing and changes when the page is saved. A journal shows no stage in Neovim, because `lsg` draws no top line for a journal; the site still labels journals.

`podcast-episode` was the other candidate: a Neovim part that plays the recording from the timestamp under the cursor would be more useful to codekiln day to day. It needs an audio player outside Neovim and touches many more requirements, so it would test the player more than the design. Starting with the small plugin follows [My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md); a follow-up issue plans the podcast part.

The site part's rule for which value counts as a stage becomes one function in the SDK that both parts call, so the label and the hint can't disagree. The editor ignores `public:: false` and namespace selection, which decide only what gets published: a person editing a private page still sees its stage. A garden that hides `maturity` with `:block-hidden-properties` chose to keep the stage off its site, so the server skips the hint there; completion, hover and the top line still work, because the person editing sees the property anyway.

### 9. Logseq parity

The plugin is off unless a garden turns it on, and Logseq 0.10.15 ignores `:lsg/plugins` (checked already by the "Logseq ignores the key" scenario). A `maturity::` value names a page in Logseq, as any property value does, so writing `maturity:: seedling` makes a `seedling` page whether or not the plugin is on. The plugin's completion offers three such values and changes no rule for which pages exist. The page cases of `.claude/rules/logseq-parity.md`:

- A page with a file, a page only links name, a page only tags name, an alias, a namespace parent, journals, hidden pages and the pages Logseq creates in every graph: the plugin reads only the `maturity::` value of the page being edited, and decides nothing about other pages. A journal page is covered under Decision 8.
- A page that only a property value names: `seedling`, `budding` and `evergreen` become such pages once written, as Logseq makes them; the server's own completion and references treat them as they treat any property value.
- A name in a different letter case: the stage matches without regard to case or to `[[ ]]`, as the site does, and the scenarios cover `Budding` and `[[Evergreen]]`.

## Risks / Trade-offs

- [A plugin's server part slows every request in a garden that turns it on] → Each hook gets the document the server already parsed, and a part for a plugin that is off never runs. `mise run lsp:perf` on a copy of the encode garden with `:page-maturity` on shows whether completion and hover still meet their targets, and the implementation pull request records the result.
- [A person shares a garden with someone whose `lsg` is older and lacks a plugin] → The older server warns about the unknown entry and keeps the rest, the same text the older publisher would stop with.
- [Two gardens open in one Neovim with different lists] → The list is kept per client, and each client serves one garden, so each buffer follows its own garden.
- [The additive-only rule blocks a plugin that must change Logseq's meaning] → No first-party plugin does today. Such a plugin would come with its own design.

## Migration Plan

None. A garden with no `:lsg/plugins` key behaves as before in every layer, and a garden with `:page-maturity` gains the editor features when it upgrades `lsg`.

## Resolved Questions

### 1 - How does the language server read `:lsg/plugins`, and what may a server part change?

With the publisher's rules, reading the file again when it is saved. A part adds completion items, hover sections, diagnostics and commands of its own, and changes none of the server's own answers. See Decisions 1, 3 and 6.

### 2 - How does the Neovim plugin learn which parts are on, without the person editing their LazyVim config?

From the `lsg/plugins` notification. The parts ship inside the plugin as Lua modules. See Decisions 4 and 5.

### 3 - Which plugin is the first to need more than one layer?

`page-maturity`. See Decision 8.

### 4 - Does third-party code reach the editor?

No. Code from outside `lsg` runs only in the published site, through `--plugin`, until a live layer needs it. The analysis leaves WebAssembly server parts as a later question.
