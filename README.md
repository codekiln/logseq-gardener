# Logseq Gardener

[![GitHub Release](https://img.shields.io/github/v/release/codekiln/logseq-gardener)](https://github.com/codekiln/logseq-gardener/releases/latest)
[![License: AGPL-3.0-only](https://img.shields.io/badge/License-AGPL--3.0--only-blue.svg)](LICENSE)

Logseq Gardener (`lsg`) is a command-line tool and Neovim plugin for notes kept as outlines in plain Markdown files. In this format each page is one file, each note is a bullet that can nest under another, and `[[Page Name]]` links one page to another. [Logseq](https://github.com/logseq/logseq), an open-source note-taking app, saves notes this way and calls a folder of them a graph; this project calls the folder a garden.

With `lsg` you can write a garden in Neovim, publish chosen pages as a website that loads quickly, and let scripts and AI engines find the file that holds any page. In Neovim, links and dates complete as you type, each day gets its own journal page, and a key moves a to-do item to its next state, such as from TODO to DOING to DONE. The project's goal is to replace the Logseq desktop app: Neovim for writing, and a published site for reading.

## Who it is for

- People who keep notes in a Logseq garden and want to write them in Neovim.
- People who want to publish some of their notes as a website without publishing the rest.
- People who let AI engines, such as Claude Code or Codex, read and edit their notes.

## Who it is not for

- Users of Logseq's newer database version, which keeps notes in a database instead of Markdown files. `lsg` reads the Markdown files that Logseq's file-based versions write, such as Logseq 0.10.15.
- Gardens written in Org mode. `lsg` reads Markdown pages only; [Garden Loading](https://codekiln.github.io/logseq-gardener/lsg/Ref/Garden%20Loading/) lists the files it reads.
- People who want a desktop app with buttons and menus. `lsg` runs in a terminal and inside Neovim.

## Install

Install `lsg` with [mise](https://mise.jdx.dev/getting-started.html):

```bash
mise use -g github:codekiln/logseq-gardener
```

Check that the shell finds it:

```sh
lsg --version
```

The Neovim plugin needs Neovim 0.12 or later. If you install plugins with lazy.nvim, as LazyVim does, save this line as `~/.config/nvim/lua/plugins/logseq-gardener.lua`:

```lua
return { { "codekiln/logseq-gardener", version = "*", opts = {} } }
```

[Install with mise](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Install%20with%20mise/) shows how to pin `lsg` for one project and how mise checks each download. [Install a Release Archive](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Install%20a%20Release%20Archive/) and [Build from Source](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Build%20from%20Source/) install it without mise.

## What you can do with it

### Write a garden in Neovim

The plugin lets Neovim complete, follow and update the links between pages. As you type, it completes `[[page links]]`, `#tags`, dates and `((block references))`, which point at one bullet on another page. You can jump from a link to its page, list every page that links to the one you are on, open today's journal page with `:Lsg journal today`, and rename a page along with every link to it. The plugin does this through `lsg lsp`, a language server it starts when you open a page of a garden. [Edit a Garden in Neovim](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Edit%20a%20Garden%20in%20Neovim/) sets it up, and the [Neovim Cheat Sheet](https://codekiln.github.io/logseq-gardener/lsg/Ref/Neovim%20Cheat%20Sheet/) lists the keys.

### Publish part of a garden as a website

`lsg publish` builds a static website from the pages you name with `--include`, such as `Recipes` and every `Recipes/…` page under it. Each page on the site shows its bullets as an outline and lists the pages that link to it. The site has a graph view, a map of how pages link to each other, and with `--search` it also has search. `lsg publish` reads `logseq/config.edn`, the garden's settings file, to choose which of the selected pages to include. You mark a page for the site with the property line `public:: true` at the top of its file, and keep it off with `public:: false`. When `logseq/config.edn` sets `:publishing/all-pages-public? true`, or the garden has no such file, `lsg publish` includes every selected page except those marked `public:: false`. Otherwise it includes only the pages marked `public:: true`. Pass `--filename-format triple-lowbar` when `logseq/config.edn` sets `:file/name-format :triple-lowbar`, which stores the page `Recipes/Bread` as `pages/Recipes___Bread.md`, and `--filename-format legacy` otherwise.

```bash
lsg publish --graph ~/notes --output site --filename-format triple-lowbar --include Recipes --search
```

In a desktop browser, a page of an `lsg` site shows its title almost at once, while Logseq's published site loads the whole garden first and takes many seconds; [Performance](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq%20Compatibility/Performance/) has the measurements. Start with the tutorial [Publish Part of a Public Garden](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Publish%20Part%20of%20a%20Public%20Garden/), then [Publish a Garden to GitHub Pages](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Publish%20a%20Garden%20to%20GitHub%20Pages/).

### Find the file behind a page

`lsg lookup` prints the path of the file that holds a page, a path a script cannot always work out from the page's title. With triple-lowbar file names, Logseq stores the page `Recipes/Bread` in `pages/Recipes___Bread.md`; a page can also take its title from a `title::` property instead of its file name, and list other names for itself in an `alias::` property. Give `lsg lookup` a page's title, one of its aliases or a journal date, and a script or an AI engine can open the file without searching file names.

```bash
lsg lookup "Recipes/Bread" --graph ~/notes --filename-format triple-lowbar
```

[Look Up a Page File](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Look%20Up%20a%20Page%20File/) covers aliases, journals and JSON output.

## Documentation

The [documentation site](https://codekiln.github.io/logseq-gardener/) has every guide and reference page. [Command Line](https://codekiln.github.io/logseq-gardener/lsg/Ref/Command%20Line/) lists the commands, and `lsg help` and `lsg <command> --help` print each command's help offline.

## Contribute or get help

To work on `lsg` itself, run `mise run setup` once in a fresh clone; a new Git worktree of a clone you have set up needs nothing more. [Contribute a Change](https://codekiln.github.io/logseq-gardener/lsg/How%20To/Contribute%20a%20Change/) and [CONTRIBUTING.md](CONTRIBUTING.md) explain the rest. Ask for help or report a bug in [GitHub Issues](https://github.com/codekiln/logseq-gardener/issues).

## License

Logseq Gardener is licensed under the [GNU Affero General Public License, version 3 only](LICENSE). [Licensing](https://codekiln.github.io/logseq-gardener/lsg/Licensing/) explains the notices for its dependencies, and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) records the code it adapts.
