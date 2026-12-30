## Context

**What exists.** The `podcast-episode` plugin has only a site part (`openspec/specs/podcast-episode-plugin`). On a published page whose `logseq-entity::` names `Logseq/Entity/Podcast/Episode`, the site's player plays the recording, the first audio embed under the page's first heading, from a chapter's timestamp or a dialogue line's timestamp. The SDK's `podcast.rs` finds the recording and the chapters, and `site/dialogue.rs` recognizes a dialogue line such as `codekiln · 01:28 — the second voice joins`. [PR #1893](https://github.com/codekiln/logseq-gardener/pull/1893) let a plugin have a server part in `lsg lsp` and a Neovim part in `lua/lsg/plugins/`, turned on by the same `:lsg/plugins` entry, with `page-maturity` as the model. Its design (Decision 8 of `first-party-plugin-parts-per-layer`) chose `page-maturity` first because it is small, and left this part to [Issue #1895](https://github.com/codekiln/logseq-gardener/issues/1895).

**What Logseq does.** Logseq 0.10.15 shows an audio embed as an `<audio>` element with the browser's own controls ([`media-link`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1047-L1080)). Text such as `18:17` in a bullet stays text: Logseq seeks no audio from it. Its `{{youtube-timestamp}}` macro seeks only a YouTube video. So this part adds something Logseq lacks, and it stays off unless a garden turns the plugin on, as [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) asks.

**Where codekiln's recordings are.** Most of codekiln's GitP session pages in logseq-encode-garden link a recording such as `../assets/.remote/logseq-encode-garden/GitP___A___Session___26___11___01-Sun___Asset___Audio___Full.mp3`; a few link a public `https` URL directly. On codekiln's computer the `assets/.remote/` folder holds only the `.dvc` files DVC writes, so none of those recordings is on disk on 2026-12-29. The garden's `asset-mounts.toml` declares that folder as a mount with a `public` base URL, and the garden's site build replaces `../assets/.remote/<mount>/` with that URL before `lsg publish` reads the pages. The schema is on [Asset/Mount](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Asset___Mount.md), which says gitpa's builds will read the same file. The public URL of the recording above answered `200` with `Accept-Ranges: bytes` on 2026-12-29, so a player can stream it and seek in it.

**Which player Neovim can start.** `.claude/rules/logseq-to-lazyvim.md` asks for the approach of the plugin LazyVim users already use for an operating-system integration. LazyVim ships no audio player and no extra for one, and no Neovim audio plugin is in common use among LazyVim users. LazyVim opens a file in another program with Neovim's own `vim.ui.open`, the function behind `gx`, which can't start a recording at a time. [mpv](https://mpv.io/) is a free command-line player on Linux, macOS and Windows that starts at a time (`--start`), streams an `https` URL, and lets another program seek it while it plays through its [JSON IPC](https://mpv.io/manual/stable/#json-ipc) socket.

## Goals / Non-Goals

**Goals:**

- In an episode page in LazyVim, one key plays the recording from the line under the cursor, in a garden that turns on `podcast-episode`.
- The server decides what a timestamp means and which recording a page has, so the site and the editor can't disagree.
- One player for each Neovim, which a second press seeks, as the site keeps one `<audio>` element.
- Works on codekiln's garden today, where the recordings are only at their public URLs.

**Non-Goals:**

- `lsg publish` reading `asset-mounts.toml`, so a garden needs no copy-and-rewrite step before publishing. It would follow from Decision 4, and needs its own design for the site's asset rules.
- A chapter list in Neovim, such as a picker of an episode's chapters or the current chapter on the top line while the recording plays.

## Decisions

### 1. The server answers `lsg.podcastEpisode`, so Neovim never reads a timestamp

The command takes the page's URI and the cursor's position, in the position encoding the client and server agreed, and answers:

```json
{ "recording": "https://…/Full.mp3", "seconds": 1097, "title": "Enter Microfreak/Preset/260 8bitfi", "episode": "Infini Pad bass and 8bitfi" }
```

`recording` is an absolute path or an `https` URL. `title` is the chapter's title, or null when the time is the recording's start. `episode` is the page's first heading, the title the site's player shows. When the page can't be played, the command answers an error whose message says why in words Neovim shows as they are: the page isn't an episode, it has no recording under its first heading, or its recording is neither on disk nor in a mount with a public URL.

This follows `lsg.pageMaturity` (Decision 8 of `first-party-plugin-parts-per-layer`): the meaning of syntax lives in Rust, in one place, and any editor that speaks LSP gets it, per [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md). The close alternative was to send the page's chapters to Neovim once and let Neovim find the line. That would move the rule for which bullet a line belongs to into Lua, and the server already knows the outline.

### 2. The time is the line's own timestamp, then its chapter's, then the start

The server finds the bullet under the cursor. Its time is, in order:

1. the bullet's own time, when it is a chapter as the site reads chapters (an H3 to H6 heading, or a bullet under `## Chapters`, whose text starts with a timestamp), or a dialogue line as the site recognizes one;
2. otherwise the time of the nearest chapter among the bullet's parents, such as the `#### 05:12 Infini Pad as bass` heading above a note written under it;
3. otherwise the recording's start.

The SDK's chapter and dialogue rules decide the first step, so a timestamp the site turns into a control is the timestamp Neovim plays from, and text such as `at 18:17` in the middle of a sentence stays text in both. The second step matches how the site's trail nests a chapter under its enclosing chapters, so a person writing notes under a chapter hears that chapter. The third step means the key always plays something on an episode page. The notification names the chapter and time, so a person never guesses which rule applied, per [My/Principle/Explicit is better than Implicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Explicit%20is%20better%20than%20Implicit.md).

### 3. The recording is the page's, as the site finds it

The recording is the first audio embed under the page's first heading, the rule the site uses, through the same `podcast::recording` function. A dialogue line plays that recording too. The site's dialogue controls without the plugin use the page's only recording, and on an episode page that is the same file.

The page is an episode when its `logseq-entity::` names `Logseq/Entity/Podcast/Episode`, matched as Logseq matches page names, with the server's index resolving aliases as the publisher's name index does.

### 4. A recording that is not on disk plays from its mount's public URL

The server resolves the embed's destination:

1. an `http` or `https` URL is the recording, and a destination with another scheme gets an error that names it;
2. a path is resolved against the page's folder, and the file is the recording when it exists;
3. otherwise, when the path lies inside a mount in the garden's `asset-mounts.toml` that has a `public` URL, the recording is `<public>/<the path inside the mount>`.

A path in no mount, or in a mount with no `public` URL, gets the error from Decision 1, which names the file. When a `.dvc` file sits beside the missing file, the message adds that DVC tracks it and that `dvc pull <path>` fetches it.

The local file comes first, so a recording on disk plays without a network and before it is pushed. Reading `asset-mounts.toml` lets the editor find a file the same way the garden's site build and gitpa's builds do, from one declaration, per [My/Principle/Simplify/Create Uniform Interfaces](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Create%20Uniform%20Interfaces.md). A garden without the file is unaffected. The SDK reads the file each time the command runs, as `lsg lsp` reads `assets/` each time completion asks, so an edit to it applies at once. The file's schema allows more keys than `path` and `public`; the server reads only those two and ignores the rest, so a mount that borrows or owns its files reads the same.

The alternatives were weaker. Playing only files on disk would play none of the recordings under `assets/.remote/`. Running `dvc pull` from Neovim would download each recording in full, tens of megabytes, before playing, and needs the bucket's credentials. A setting in `logseq/config.edn` that repeats each mount's URL would keep two declarations in step.

### 5. Neovim plays the recording in mpv, and keeps one player

The Neovim part starts mpv with no window and no terminal output, at the answer's `seconds`, with the episode and chapter as its media title, and an IPC socket under `stdpath("run")` named with Neovim's process id, such as `lsg-mpv-<pid>.sock`, so two Neovims never seek or close each other's player. Each Neovim keeps its own player; two Neovims that each play a recording play both. A second press while that mpv runs the same recording, playing or paused, sends it a seek through the socket, and resumes it when paused. A press on another episode closes that mpv and starts a new one at the time. So one recording plays at a time, as the site keeps one `<audio>` element. mpv quits when Neovim exits.

Building the part settled these details. The notification and mpv's media title cut the episode and chapter titles at a space to 48 characters, as the site's entry does for its player trail, because a bullet under `## Chapters` can be a whole sentence; the server's `title` stays whole. A socket's path must stay under about 100 characters, so when `stdpath("run")` falls back to a long `TMPDIR`, the socket goes in `/tmp`.

mpv is the player because nothing LazyVim users share plays audio from a time (see Context), and mpv does on every platform Neovim runs on, from a stream as well as a file. Neovim starts it with `vim.system`, and talks to the socket with `vim.uv`, both built in, so the part adds no Neovim plugin and needs no `optional = true` spec in `lazy.lua`. The docs credit mpv and link its manual. VLC was the other candidate; its command-line control is less complete, and `mpv` is already the player codekiln has installed.

Without mpv, Neovim opens an `https` recording with `vim.ui.open` at `<url>#t=<seconds>`, which a browser plays from that time ([Media Fragments URI](https://www.w3.org/TR/media-frags/#naming-time)), and says that mpv would keep the player in Neovim's control. For a file on disk it says that mpv is needed to start at a time, and plays nothing. `:checkhealth lsg` reports whether `mpv` is on `PATH` when `podcast-episode` is on.

### 6. `<localleader>e` plays the episode, with `:Lsg episode` and its pause and stop

| Key or command | Does | Which-key name |
|---|---|---|
| `<localleader>e` | Plays the recording from the line under the cursor | `Play episode from here` |
| `:Lsg episode` | The same | |
| `:Lsg episode pause` | Pauses or resumes the player | |
| `:Lsg episode stop` | Closes the player | |

The mnemonic is **e** for **episode**, the word in the plugin's name and the entity type. `e` is free under `<localleader>` in an `lsg` buffer. LazyVim's own `<localleader>` keys, such as `<localleader>e` in its Haskell extra, belong to other filetypes, and its Markdown extra maps none. The key is buffer-local and exists while the Neovim part is attached, which is in every buffer of a garden that turns the plugin on; on a page that is not an episode it shows the server's error. A garden without the plugin gets no key and no which-key entry. `:Lsg episode pause` and `:Lsg episode stop` with no player running say that no episode is playing. `:Lsg episode` in such a garden shows the server's error that names `:podcast-episode` and where to turn it on, as every plugin command does.

Pause and stop are subcommands without keys. A person controls a playing recording less often than they start one, and both act on the one player whatever the cursor is on. Leaving them without keys keeps `<localleader>` for things done while writing, per [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md). A later key can join them if the commands prove common.

### 7. This change plans, and a follow-up builds

The work spans the SDK, a new dependency for `asset-mounts.toml`, the server part, a Lua part that drives an outside program, and the docs, so it gets its own pull request under [Issue #1959 · Build the podcast-episode Neovim part](https://github.com/codekiln/logseq-gardener/issues/1959), per [My/Principle/Problem/Solving/3 - Incremental and Iterative Improvement](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Problem___Solving___3%20-%20Incremental%20and%20Iterative%20Improvement.md). `tasks.md` lists that work.

This change modifies the requirement "A part for each layer under one id", which `first-party-plugin-parts-per-layer` adds. Sync and archive this change only after that change's specs reach `openspec/specs/` ([Issue #1899](https://github.com/codekiln/logseq-gardener/issues/1899)).

### 8. Logseq parity

The part decides nothing about which pages exist. It reads only the open page: its `logseq-entity::` value, its outline and its recording. The page cases of `.claude/rules/logseq-parity.md`:

- A page with a file: the command reads the open buffer, so it works on any page open in Neovim, saved or not.
- A page that only links, tags or a property value name, an alias, a namespace parent with no file, a journal without a file, and the pages Logseq creates in every graph: none of these can be the open buffer, so none can be played. A journal with a file plays when its properties name the episode type, as the site's rule allows.
- An alias and a different letter case of the type's name: `logseq-entity:: [[logseq/entity/podcast/episode]]` or an alias of that page marks an episode, as the site matches it. The specs cover both.
- A page hidden by `public:: false` or `:hidden`: the part ignores both, because they decide only what gets published; a person editing a private episode can still play it, as `page-maturity` shows a private page's stage.

## Risks / Trade-offs

- [mpv's IPC differs between versions, such as the arguments of `loadfile`] → The part sends only `seek`, `set_property pause`, `cycle pause` and `quit`, and starts a new mpv for another recording instead of loading it into the running one. The tests run against the installed mpv.
- [A stream needs a network] → The local file comes first; when mpv exits with an error before playing, Neovim shows that mpv could not load the recording and names the URL.
- [`asset-mounts.toml` is codekiln's convention, not Logseq's] → `lsg` reads only `path` and `public`, and a garden without the file is unaffected. If the schema changes, [Asset/Mount](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Asset___Mount.md) is the one place it changes.
- [A socket left from a crashed mpv] → The part removes a socket no process answers before it starts a new player.

## Migration Plan

None. A garden that turns on `podcast-episode` gains the key when it upgrades `lsg`; the site's player is unchanged.
