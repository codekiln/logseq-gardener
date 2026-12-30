## Why

codekiln writes podcast episode pages in LazyVim: chapter headings and spoken lines, each led by a timestamp. To hear the moment a line describes, they open the published site and press its timestamp. A plugin can now have a part in the editor ([PR #1893](https://github.com/codekiln/logseq-gardener/pull/1893)), which deferred this podcast part as the one codekiln would use most ([Issue #1895](https://github.com/codekiln/logseq-gardener/issues/1895)). Neovim can't play audio, so it starts a player outside itself. No Neovim plugin for this is in common use, so the plan picks mpv, a free command-line player that Neovim can start at a time and seek later. But codekiln's recordings live in remote storage, not on disk, and only the garden's mount file knows their URLs. The plan reads that file; the design's Context compares the options.

## What Changes

- `podcast-episode` gains a server part and a Neovim part, so the one `:lsg/plugins` entry that turns on the site's player also turns on playing from Neovim.
- The server part answers a new `lsg.podcastEpisode` command with the episode's recording, the seconds to start at and the chapter's title, for the line under the cursor. Neovim never reads a timestamp itself.
- The recording is the local file when it is on disk, or the public URL of a file kept in a remote mount that the garden's `asset-mounts.toml` declares.
- In an episode page, `<localleader>e` and `:Lsg episode` play the recording in mpv from the line under the cursor. Pressing it again seeks the same player. `:Lsg episode pause` pauses or resumes, and `:Lsg episode stop` closes the player.
- Without mpv, Neovim opens a recording URL in the browser at the time, or says that mpv is needed for a file on disk. `:checkhealth lsg` says whether mpv is found.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `podcast-episode-plugin`: the plugin gains a server part, which finds the recording and the time at a cursor, and a Neovim part, which plays it.
- `first-party-plugins`: `podcast-episode` has a site, a server and a Neovim part.

## Impact

- `crates/logseq-gardener-sdk/src/podcast.rs`: one function that finds the time at a place in the page, shared by the server part and tests.
- `crates/logseq-gardener-sdk/src/site/dialogue.rs`: the dialogue line recognizer becomes reachable from `podcast.rs`.
- `crates/logseq-gardener-sdk`: reads `asset-mounts.toml`, which adds the `toml` crate.
- `crates/logseq-gardener-sdk/src/first_party.rs`: `PodcastEpisode` lists three parts.
- `crates/logseq-gardener-lsp/src/features/plugins/podcast_episode.rs` and its arm in `plugins.rs`: the `lsg.podcastEpisode` command.
- `crates/logseq-gardener-sdk/Cargo.toml`: the `toml` crate.
- `lua/lsg/plugins/podcast_episode.lua`, `lua/lsg/commands.lua`, `lua/lsg/health.lua`: the key, the subcommand, the player and the health check.
- `logseq-gardener-docs`: `lsg/Ref/First-Party-Plugins`, the Assets page of `lsg/Ref/Logseq-Desktop-in-Neovim`, the Neovim Cheat Sheet, and a `lsg/Keymap` page for the key.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md)
- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md)
- [My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md)
- [My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md)
