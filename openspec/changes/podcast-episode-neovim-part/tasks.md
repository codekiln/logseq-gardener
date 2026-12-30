## 1. Find the time and the recording in the SDK

- [x] 1.1 Make the dialogue line recognizer in `site/dialogue.rs` reachable from `podcast.rs`, without changing what the site renders.
- [x] 1.2 Add `podcast::moment_at(blocks, offset)` that returns the time and title for the bullet at an offset in the page source: its own chapter or dialogue time, then its nearest parent chapter, then the start. Cover each scenario of "Answer the recording and time at a cursor" with unit tests.
- [x] 1.3 Add a reader for `asset-mounts.toml` that returns each mount's `path` and `public`, with the `toml` crate, and a resolver that turns an embed destination into a local file or a public URL, as "Find a recording that is not on disk" says. Test the file, mount, file-inside-mount and DVC cases.
- [x] 1.4 List site, server and Neovim as the parts of `FirstParty::PodcastEpisode`, and update the parts test.

## 2. Answer `lsg.podcastEpisode` in the server

- [x] 2.1 Add `crates/logseq-gardener-lsp/src/features/plugins/podcast_episode.rs` with the command, and its arm in `plugins::command`. Resolve the episode type with the server's index so aliases and letter case match.
- [x] 2.2 Test the command against a fixture garden with an episode page, a dialogue line, an alias of the type, a `public:: false` episode, a page that is not an episode and the plugin off.

## 3. Play the episode in Neovim

- [ ] 3.1 Add `lua/lsg/plugins/podcast_episode.lua` with `attach` and `detach` that map and unmap `<localleader>e` with the which-key name `Play episode from here`.
- [ ] 3.2 Start mpv with `vim.system`, `--no-video`, `--no-terminal`, `--start`, `--force-media-title` and an IPC socket under `stdpath("run")` named with Neovim's process id; seek and pause through the socket with `vim.uv`; close mpv on `stop`, on another recording and on `VimLeavePre`; remove this Neovim's socket when no process answers it; report an mpv that exits with an error before playing; say that no episode is playing for `pause` or `stop` with no player.
- [ ] 3.3 Without mpv, open an `https` recording with `vim.ui.open` at `#t=<seconds>`, and say that mpv is needed for a file on disk.
- [ ] 3.4 Add `episode`, `episode pause` and `episode stop` to `:Lsg` in `lua/lsg/commands.lua`, with completion.
- [ ] 3.5 Report mpv in `:checkhealth lsg` for a garden that turns on `podcast-episode`.
- [ ] 3.6 Test the key, the subcommands, the seek of a running player and the fallback in the headless Neovim tests, with mpv's `--ao=null`, and install mpv in the CI job that runs them; the fallback tests stub `mpv` off `PATH`.

## 4. Document and try it

- [ ] 4.1 Update `lsg/Ref/First-Party-Plugins`: the parts table, an "In Neovim" section for `podcast-episode` that credits mpv and links its manual, and the `lsg.podcastEpisode` answer.
- [ ] 4.2 Add a row to `lsg___Ref___Logseq-Desktop-in-Neovim___Assets.md` for playing an audio embed from a timestamp, with `<localleader>e`, status Works and a Learn it link, so `mise run docs:check` passes.
- [ ] 4.3 Add `<localleader>e` and `:Lsg episode` to the Neovim Cheat Sheet and a `lsg/Keymap` page for the key.
- [ ] 4.4 Try it with `mise run nvim:try --garden <logseq-encode-garden>` on `GitP/A/Session/26/11/01-Sun`: a chapter heading, a note under a chapter, a second press and `:Lsg episode stop`. Record what happened in the pull request.
- [ ] 4.5 Run `mise run lsp:perf` with `:podcast-episode` on, and record that completion and hover still meet their targets.
- [ ] 4.6 Sync and archive this change only after Issue #1899 brings `first-party-plugin-parts-per-layer`'s specs into `openspec/specs/`, because this change modifies one of its requirements.
