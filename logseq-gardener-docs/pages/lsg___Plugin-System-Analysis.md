tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Ref/First-Party Plugins]], [[lsg/Ref/Plugin Host API]], [[lsg/Language-Server]], [[lsg/Rendering in Neovim]]

- # Plugin System Analysis
	- Logseq's plugins let a person change how Logseq behaves, and people who keep their garden with `lsg` will want the same: in LazyVim through `lsg`'s language server and Neovim plugin, on the site `lsg publish` builds, and in the live web view that [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306) plans to keep in sync with LazyVim. The sections below compare how Logseq 0.10.15, Obsidian, and Neovim with LazyVim let a plugin change the app with what `lsg`'s `:lsg/plugins` does today, and end with a first design for `lsg` and the questions it leaves open.
	- In short: a choice about how one person likes to see their garden, such as finished tasks without a line through them, becomes an option of the part of `lsg` that draws it, such as `require("lsg").setup()` in Neovim. A feature the garden's pages rely on, such as the `:podcast-episode` plugin, stays turned on by `:lsg/plugins` in the garden's `logseq/config.edn`, and that one entry should turn on the feature's code in the language server, the Neovim plugin and the published site together. The language server stays the only part of `lsg` that decides what Logseq syntax means.
	- ## How Logseq, Obsidian, LazyVim and lsg let a plugin change the app
		- ### Logseq 0.10.15
			- **What a plugin can change.** A plugin calls the app through the `logseq` object of [`@logseq/libs`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts): `logseq.Editor` reads and writes blocks and adds slash commands and block menu items, `logseq.DB` queries the graph and listens for changed blocks, `logseq.App` adds commands, toolbar items and macro renderers, and `provideStyle` and `provideUI` add CSS and HTML to the app. A theme is a plugin that only adds CSS.
			- **Where it runs.** In the desktop app, each plugin runs in its own iframe, or in a shadow DOM, and reaches the graph by messages to the app ([`LSPlugin.caller.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.caller.ts)). Nothing runs in Logseq's published site.
			- **How it is turned on.** A person installs a plugin from the marketplace, or loads an unpacked one in developer mode, and turns it on in Settings. The choice belongs to the person's app, not to the graph. A graph can also carry `logseq/custom.css` and `logseq/custom.js`.
			- **How it stays safe.** The iframe keeps a plugin's code and styles apart from the app's, and the plugin reaches the graph only through the API. The iframe is not presented as a security boundary, so a person installs only plugins they trust.
		- ### Obsidian
			- **What a plugin can change.** A plugin is a class with `onload` and `onunload`. It adds commands, settings tabs and views, changes the editor with a [CodeMirror 6 extension](https://docs.obsidian.md/Plugins/Editor/Editor+extensions), and changes Reading view with a [Markdown post processor](https://docs.obsidian.md/Plugins/Editor/Markdown+post+processing), which edits the HTML after Markdown is rendered. A [CSS snippet](https://obsidian.md/help/snippets) changes only the look.
			- **Where it runs.** In the app's own process, with the app's access.
			- **How it is turned on.** Community plugins stay off until the person turns off Restricted mode; then each plugin has its own switch. Plugins and their settings live in the vault's configuration folder, so they travel with the vault. Each plugin has a [`manifest.json`](https://docs.obsidian.md/Reference/Manifest) with an `id`, a `version` and a `minAppVersion`.
			- **How it stays safe.** It doesn't. The [plugin security page](https://obsidian.md/help/plugin-security) says "Obsidian cannot reliably restrict plugins to specific permissions or access levels": a plugin can read files, use the network and install programs. Restricted mode, on by default, is the protection.
		- ### Neovim and LazyVim
			- **What a plugin can change.** Anything Lua can reach in Neovim. Three parts of that matter here: `opts`, the settings a plugin's `setup()` receives; autocommands, which run code on an event such as opening a buffer or receiving semantic tokens; and highlight groups, which decide how text looks.
			- **Where it runs.** In Neovim's process.
			- **How it is turned on.** A [lazy.nvim](https://lazy.folke.io/spec) spec names the plugin, and the person's own spec for the same plugin merges its `opts` over LazyVim's. LazyVim's extras are specs a person turns on by name. The choice lives in the person's Neovim configuration, not in the files they edit.
			- **How it stays safe.** It doesn't; a person runs only plugins they trust. A highlight group defined with `default = true` gives way to a colour scheme or to the person's own definition, so a plugin's look never overrides the person's.
		- ### lsg today
			- **What a plugin can change.** Only the published site. A [[lsg/Ref/First-Party Plugins]] entry adds a browser module and stylesheet, and a build step that adds rows and page metadata. A site plugin from `lsg publish --plugin` uses the same [[lsg/Ref/Plugin Host API]] and [[lsg/Ref/Build Plugin Protocol]]. The language server and the Neovim plugin have no plugins; the Neovim plugin has settings in `setup()`.
			- **Where it runs.** A first-party build step runs inside `lsg publish`. A `--plugin` build command runs as a separate program on the publishing machine. A browser module runs in the reader's browser.
			- **How it is turned on.** First-party plugins by `:lsg/plugins` in the garden's `logseq/config.edn`; other plugins by `--plugin` on the command line. Neovim settings by lazy.nvim `opts`.
			- **How it stays safe.** First-party code ships in the `lsg` binary, so every garden runs the same reviewed code at the same version. A plugin receives only the page properties readers can already see, and the build checks every manifest and contribution. Neither the browser module nor the build command is isolated.
	- ## What lsg keeps from Logseq, Obsidian and Neovim
		- `lsg` should keep what a garden means in the garden, where everyone who opens it shares it, and keep how one person likes to see it in that person's own settings. Logseq mostly splits it this way: each person turns plugins on in their own app, though a graph's `logseq/custom.css` lets its owner share a look with everyone who opens the graph. LazyVim keeps every choice in the person's own Neovim configuration.
		- Logseq, Obsidian and Neovim each ask a person to install only plugins they trust, because a plugin's code can reach more than the app means to give it. `lsg` builds its first-party plugins into the `lsg` binary, where they are reviewed and released with the rest of `lsg`, and that is safer than what Logseq, Obsidian or Neovim offer. `lsg` can keep plugins written by others to the published site until the language server, the Neovim plugin or the live web view needs them.
		- Logseq, Obsidian and Neovim each let a person change how text looks without changing what the app knows about it: Logseq with CSS, Obsidian with CSS snippets and Markdown post processors, Neovim with highlight groups. `lsg` already works this way: the language server marks the first line of a finished task, and Neovim's highlight groups decide whether that line is struck through.
	- ## What plugins would need from the language server, the Neovim plugin, the publisher and the live web view
		- **The language server.** It decides what Logseq syntax means for every editor, so a plugin that changes meaning, such as a new task marker, would need a part here. The first such parts can be Rust compiled into `lsg`, turned on by `:lsg/plugins` as the publisher's are. Anything only about looks stays out of the server.
		- **The Neovim plugin.** Personal display choices are `setup()` options, the LazyVim way. A plugin with a Neovim part would ship a lazy.nvim spec beside `lsg`'s, as `lazy.lua` already does for blink.cmp and nvim-lint.
		- **The publisher.** It already has plugins. It needs the same switch as the other layers, and class names that match Logseq's, so a garden's `logseq/custom.css` applies to its site as it does in Logseq.
		- **A live web UI kept in sync with LazyVim.** It would read the garden from the same process that serves the language server, so both views see each edit at once. Its plugins would use the browser module contract of the [[lsg/Ref/Plugin Host API]], with new events for edits, so a site plugin also works in the live view.
	- ## Worked example: no strikethrough on DONE tasks
		- codekiln finds that the line through a finished task in LazyVim makes the text harder to read. Logseq strikes through `DONE`, `CANCELED` and `CANCELLED` blocks, so `lsg` does too by default.
		- ### Where the line comes from
			- **Logseq**: [`block.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.css#L216-L220) gives `.done`, `.canceled` and `.cancelled` `text-decoration: line-through`.
			- **lsg in Neovim**: the language server gives every token on the first line of a finished task the `deprecated` modifier ([`features/tokens.rs`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-lsp/src/features/tokens.rs)). Neovim colours that modifier with `@lsp.mod.deprecated`, which links to `DiagnosticDeprecated`, which is struck through.
			- **lsg's site**: `outline.css` gives `.task-done` a line through and lower opacity.
		- ### How each model would turn it off
			- **Logseq**: one rule in the graph's `logseq/custom.css`, or a theme plugin that calls `provideStyle` with the same rule:
				- ~~~css
				  .done, .canceled, .cancelled { text-decoration: none; }
				  ~~~
			- **Obsidian**: a CSS snippet that sets `--checklist-done-decoration`, the variable for a checked item's text decoration, to `none`.
			- **Neovim and LazyVim**: one line in the person's Neovim configuration clears the highlight group that draws the line in Markdown buffers, and finished tasks keep their normal colour. Deprecated code in other languages keeps its line.
				- ~~~lua
				  vim.api.nvim_set_hl(0, "@lsp.mod.deprecated.markdown", {})
				  ~~~
				- The language server still marks which tasks are finished; only the look changes.
			- **lsg's site**: a `--stylesheet` rule on `.task-done`. Because the site's class is not Logseq's `.done`, the Logseq rule above does not carry over today.
		- ### What lsg will do
			- This is a display preference, so it is a setting of the Neovim plugin, not a plugin. [Issue #1310 · Add a Neovim option to show finished tasks without a line through](https://github.com/codekiln/logseq-gardener/issues/1310) adds an option to `require("lsg").setup()` that leaves the line off finished tasks. The option is off by default, so `lsg` keeps Logseq's look until a person turns it on.
			- [Issue #1311 · Give published tasks Logseq's done and canceled classes](https://github.com/codekiln/logseq-gardener/issues/1311) makes the site use Logseq's class names, so one rule in `logseq/custom.css` changes both Logseq and the site.
	- ## Recommended first design
		- Keep a personal display preference as a setting of the layer that draws it: a `setup()` option in Neovim, a stylesheet rule on the site. Add no plugin machinery for it.
		- Keep `:lsg/plugins` in `logseq/config.edn` as the one switch for garden behaviour, and make it turn on every layer of a plugin at once. A first-party plugin keeps one id and gains a part for each layer that needs one: a server part in Rust, a Neovim part as a lazy.nvim spec, and the site part it has today. [Issue #1312 · Plan one plugin id with a part for each lsg layer](https://github.com/codekiln/logseq-gardener/issues/1312) plans this as an OpenSpec change.
		- Keep third-party plugins to the published site, where `--plugin` already works, until a live layer needs them.
		- Plan the live web UI around the language server's process, and let its plugins use the browser module contract the site already has. [Issue #1313 · Explore a live web view that stays in sync with LazyVim](https://github.com/codekiln/logseq-gardener/issues/1313) starts with a prototype.
	- ## Open questions
		- Should a personal preference that every view shares, such as the strikethrough, live in one per-person `lsg` settings file that Neovim, the site build and the live view all read? Logseq keeps such settings in the person's app; `lsg` has no per-person file yet.
		- Should the server part of a plugin ever be code from outside `lsg`, for example WebAssembly, or stay first-party Rust?
		- How much of Logseq's `@logseq/libs` API should the live web UI offer, so that existing Logseq plugins could run in it?
