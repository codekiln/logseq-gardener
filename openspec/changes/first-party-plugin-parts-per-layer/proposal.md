## Why

A garden turns on a plugin that ships inside `lsg`, such as the podcast player, with one entry in its `logseq/config.edn`, but that entry reaches only the published site. A plugin that defines what a property means, such as the stage a page's `maturity::` property names, can't help the person writing the page in LazyVim. codekiln wants one system where LazyVim and the web view show the same garden ([Epic #1306](https://github.com/codekiln/logseq-gardener/issues/1306)), so a plugin has to reach every view. The [Plugin System Analysis](https://codekiln.github.io/logseq-gardener/lsg/Plugin-System-Analysis/) compared Logseq, Obsidian and LazyVim. It recommends keeping that one entry as the switch and adding code to each plugin for each view that needs it. A second switch in Neovim's own settings was the close alternative, but a person would then keep two lists in step. The design's Context sets out the comparison.

## What Changes

- `lsg lsp` reads `:lsg/plugins` from the garden's `logseq/config.edn` and runs the server part of each turned-on plugin. A server part can add completion items, hover text, diagnostics and commands of its own to the server's answers, and can't change or remove those answers.
- `lsg lsp` tells the Neovim plugin which plugins are on and which parts each has, when the server starts and each time `:lsg/plugins` changes. The Neovim plugin turns on the Lua part of each one for that garden's buffers. The person changes nothing in their LazyVim configuration.
- An entry the server can't use leaves the server running: the other plugins stay on, and Neovim shows the error the publisher would print.
- `:checkhealth lsg` lists the plugins the garden turns on and the parts each one has.
- `page-maturity` becomes the first plugin with a part in every layer: completion of the three stages after `maturity::`, hover text that describes the stage, a hint on a value the site won't label, and the stage beside the page title in Neovim's top line.
- Code from outside `lsg` still runs only in the published site, through `lsg publish --plugin`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `first-party-plugins`: `:lsg/plugins` turns on a plugin's parts in the language server and the Neovim plugin as well as the published site, with the editor's handling of an entry it can't use and the limit on code from outside `lsg`.
- `page-maturity-plugin`: the plugin gains a server part and a Neovim part.

## Impact

- `crates/logseq-gardener-sdk/src/first_party.rs`: each `FirstParty` variant says which parts it has.
- `crates/logseq-gardener-lsp`: reads the key, runs server parts in completion, hover, diagnostics and commands, and sends the `lsg/plugins` notification.
- `lua/lsg/`: a handler for the notification, a `lsg.plugins` folder with one module per Neovim part, and a section in `health.lua`.
- `logseq-gardener-docs`: `lsg/Ref/First-Party-Plugins` and the Neovim pages that describe `page-maturity`.

## Citations

- [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md)
- [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)
- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Make Illegal States Unrepresentable](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Make%20Illegal%20States%20Unrepresentable.md)
- [My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md)
- [My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
