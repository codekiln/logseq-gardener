## Purpose

A garden that publishes podcast episodes can turn on `podcast-episode`, so a reader can keep a recording playing while moving between pages and can start the recording from a chapter heading, a timestamp-led bullet or a dialogue line.

## Requirements

### Requirement: Find an episode's recording

The plugin SHALL apply to a published page whose `logseq-entity::` value names `Logseq/Entity/Podcast/Episode`, matched as Logseq matches page names. The recording SHALL be the first audio embed among the descendants of the page's first heading block. A page of that type without such an embed SHALL get no entry and one build diagnostic naming the page. The entry SHALL hold the recording URL and the first heading's text as the title.

#### Scenario: Episode with a recording

- **WHEN** `GitP/A/Session/26/10/24-Sat` is published with the plugin on
- **THEN** its entry holds the URL of `GitP___A___Session___26___10___24-Sat___Asset___Audio___Full.mp3` and the title `The Unstable over USB`

#### Scenario: Older episode shape

- **WHEN** `GitP/A/Session/26/09/24-Thu`, typed only with `[[Logseq/Entity/Podcast/Episode]]`, is published with the plugin on
- **THEN** its entry holds the URL of its `Synth___Full.mp3` recording

#### Scenario: Type without a recording

- **WHEN** `GitP/A` carries the episode type and has no audio embed under its first heading
- **THEN** it gets no entry, requests no plugin file, and the build lists one diagnostic naming `GitP/A`

### Requirement: Read an episode's chapters

The entry SHALL list chapters in page order: each H3 to H6 heading whose text starts with a `M:SS`, `MM:SS` or `H:MM:SS` timestamp, and each bullet at any depth under a `## Chapters` heading whose text starts with one. A chapter SHALL hold its block anchor, its start in seconds, its title and the enclosing chapter. A timestamp elsewhere in a block or inside code SHALL stay text. The entry SHALL stay within 64 KB.

#### Scenario: Chapter heading

- **WHEN** `GitP/A/Session/26/11/01-Sun` has the heading `18:17 Enter Microfreak/Preset/260 8bitfi`
- **THEN** its entry has a chapter starting at 1,097 seconds with that heading's anchor

#### Scenario: Timestamp-led bullet

- **WHEN** a bullet under `## Chapters` on `GitP/A/Session/26/11/01-Sun` reads `05:15 - the bass comes in`
- **THEN** its entry has a chapter starting at 315 seconds whose enclosing chapter is the heading `05:12 Infini Pad as bass`

#### Scenario: Timestamp in code or mid-text

- **WHEN** a block under `## Chapters` reads `` `05:15` in code `` or `the second voice joins at 01:28`
- **THEN** that block adds no chapter

#### Scenario: Largest episode

- **WHEN** `GitP/A/Session/26/10/20-Tue`, with about 120 timestamps, is published with the plugin on
- **THEN** its entry is under 64 KB and the page stays within the `[desktop]` and `[phone]` budgets

### Requirement: Keep the recording playing across pages

When a reader starts an episode's recording, the module SHALL play it in one `<audio>` element in a persistent region outside `<main>`, with the native controls and the episode's title linked to its page. The recording SHALL keep playing through same-document navigation, Back and Forward. Opening another episode SHALL leave the playing recording in place until the reader starts the other episode's recording.

#### Scenario: Follow a link while playing

- **WHEN** a reader starts the recording on `GitP/A/Session/26/10/24-Sat` and follows a link to `GitP/A`
- **THEN** the same `<audio>` element keeps playing without restarting

#### Scenario: Open another episode

- **WHEN** the recording of `GitP/A/Session/26/10/24-Sat` is playing and the reader opens `GitP/A/Session/26/10/29-Thu` and then starts that page's recording
- **THEN** the player keeps the first recording until the reader starts the second, then plays the second from its start

### Requirement: Seek from chapters and timestamp-led bullets

On an episode page, the module SHALL turn the timestamp of each chapter in the entry into a control that plays the recording in the player from that chapter's start. The player SHALL show the current chapter and its enclosing chapters while the recording plays.

#### Scenario: Seek from a heading

- **WHEN** a reader selects the timestamp of `18:17 Enter Microfreak/Preset/260 8bitfi` on `GitP/A/Session/26/11/01-Sun`
- **THEN** the player plays the recording from 18:17 and shows that chapter

#### Scenario: Seek from a bullet

- **WHEN** a reader selects `05:15` in `05:15 - the bass comes in` on `GitP/A/Session/26/11/01-Sun`
- **THEN** the player plays the recording from 5:15 and shows the bullet's chapter with its enclosing chapter

#### Scenario: Hand-annotated chapter

- **WHEN** a reader selects a timestamp-led bullet in the hand-annotated chapter of `GitP/A/Session/26/10/29-Thu`
- **THEN** the player plays the recording from that bullet's time

### Requirement: Seek from dialogue lines

On an episode page, the module SHALL handle the `lsg:media-seek` event that a dialogue line fires: it SHALL cancel the event and play the page's recording in the player from the line's time.

#### Scenario: Dialogue line

- **WHEN** a reader selects a dialogue timestamp on `GitP/A/Session/26/10/24-Sat`
- **THEN** the player plays the recording from that time and the page's inline `<audio>` stays paused

### Requirement: Show the recording link and playback status

The player SHALL show a `Full recording` link to the URL of the recording it holds, opening in a new tab. Its polite live status SHALL read `Playing`, `Paused` or `Ended` as the recording starts playing, pauses or ends, and SHALL report a load or seek failure. The current chapter in the player's trail SHALL carry `aria-current="true"`, and no other trail link SHALL carry it. The player's `<audio>` element SHALL have the accessible name `Full episode recording` while it is in the player.

#### Scenario: Full recording link

- **WHEN** the player holds the recording of `GitP/A/Session/26/10/24-Sat`
- **THEN** its `Full recording` link points to the URL of `GitP___A___Session___26___10___24-Sat___Asset___Audio___Full.mp3` and opens in a new tab

#### Scenario: Another episode takes over

- **WHEN** the reader starts the recording of `GitP/A/Session/26/10/29-Thu` from its Play button while the player holds `GitP/A/Session/26/10/24-Sat`
- **THEN** the `Full recording` link points to the `29-Thu` recording

#### Scenario: Playback status

- **WHEN** a reader starts the recording, pauses it, and later lets it play to its end
- **THEN** the status reads `Playing`, then `Paused`, then `Ended`

#### Scenario: Recording fails to load

- **WHEN** the recording's request fails
- **THEN** the status says the recording could not load

#### Scenario: Current chapter in the trail

- **WHEN** a reader selects `05:15` in `05:15 - the bass comes in` on `GitP/A/Session/26/11/01-Sun`
- **THEN** the trail's link to that bullet carries `aria-current="true"` and the link to its enclosing chapter `Infini Pad as bass` does not

#### Scenario: Accessible name of the recording

- **WHEN** the player holds a recording
- **THEN** its `<audio>` element has the accessible name `Full episode recording`, and when the module is cleaned up the element returns to its page with the name the page gave it

### Requirement: Page without the module

When the module is absent, fails to load or throws during setup, an episode page SHALL show its inline `<audio>` element and its timestamps as text, as the same page does without the plugin.

#### Scenario: Module fails

- **WHEN** the module's request fails on `GitP/A/Session/26/10/24-Sat`
- **THEN** the inline recording plays from its own controls and dialogue lines seek it, as without the plugin

### Requirement: Answer the recording and time at a cursor

When a garden turns on `podcast-episode`, `lsg lsp` SHALL answer the command `lsg.podcastEpisode` with a page's URI and a position, in the position encoding the client and server agreed. On a page whose `logseq-entity::` value names `Logseq/Entity/Podcast/Episode`, matched as Logseq matches page names, aliases and letter case included, it SHALL answer `recording`, `seconds`, `title` and `episode`:

- `recording` SHALL be the page's recording as the site finds it, resolved as the next requirement says;
- `seconds` SHALL be the time of the bullet at the position when that bullet is a chapter as the site reads chapters or a dialogue line as the site recognizes one; otherwise the time of the nearest chapter among the bullet's parents; otherwise 0;
- `title` SHALL be the chapter's title when the bullet or a parent is a chapter, the text after the timestamp and its dash for a dialogue line, and null when `seconds` falls back to the recording's start;
- `episode` SHALL be the text of the page's first heading.

The command SHALL read the open buffer, and SHALL ignore what decides only which pages get published: `public:: false`, `:hidden` and the namespaces chosen for publishing. It SHALL answer an error whose message says why when the page is not an episode, has no audio embed under its first heading, or has a recording it cannot resolve.

#### Scenario: Chapter heading

- **WHEN** the cursor is on `### 18:17 Enter Microfreak/Preset/260 8bitfi` in `GitP/A/Session/26/11/01-Sun`
- **THEN** the answer has `seconds` 1097 and `title` `Enter Microfreak/Preset/260 8bitfi`

#### Scenario: Timestamp-led bullet under Chapters

- **WHEN** the cursor is on the bullet starting `05:15 - the bass comes in` under `## Chapters` in that page
- **THEN** the answer has `seconds` 315

#### Scenario: Dialogue line

- **WHEN** the cursor is on a dialogue line `codekiln · 01:28 — the second voice joins` in an episode page
- **THEN** the answer has `seconds` 88, `title` `the second voice joins` and the page's recording

#### Scenario: Note under a chapter

- **WHEN** the cursor is on a note with no timestamp under `#### 05:12 Infini Pad as bass`
- **THEN** the answer has `seconds` 312 and `title` `Infini Pad as bass`

#### Scenario: Timestamp in the middle of text

- **WHEN** the cursor is on `the second voice joins at 01:28` with no chapter among its parents
- **THEN** the answer has `seconds` 0 and `title` null

#### Scenario: Type written in another case or through an alias

- **WHEN** a page carries `logseq-entity:: [[logseq/entity/podcast/episode]]`, or names a page whose `alias::` is `Logseq/Entity/Podcast/Episode`
- **THEN** the command answers as for an episode page

#### Scenario: Private episode

- **WHEN** an episode page carries `public:: false`
- **THEN** the command answers as for a public episode

#### Scenario: Not an episode

- **WHEN** the command runs on a page without the episode type
- **THEN** it answers an error saying the page is not a `Logseq/Entity/Podcast/Episode`

#### Scenario: Plugin off

- **WHEN** the garden's `:lsg/plugins` lacks `:podcast-episode`
- **THEN** the command answers the error that names `:podcast-episode` and `:lsg/plugins` in `logseq/config.edn`

### Requirement: Find a recording that is not on disk

The server SHALL resolve the recording's destination as follows: an `http` or `https` URL SHALL be the recording; a destination with another scheme SHALL give an error that names it; a path SHALL be resolved against the page's folder and SHALL be the recording when that file exists; otherwise, when the path lies inside the `path` of a mount in the garden's `asset-mounts.toml` that has a `public` URL, the recording SHALL be that URL, `/`, and the rest of the path inside the mount. The server SHALL read `asset-mounts.toml` each time it answers, and SHALL read only each mount's `path` and `public`. A path it cannot resolve SHALL give an error that names the path; when a `.dvc` file sits beside the missing file, the message SHALL add that `dvc pull <path>` fetches it.

#### Scenario: File on disk

- **WHEN** the page embeds `../assets/full.mp3` and `assets/full.mp3` exists
- **THEN** `recording` is the file's absolute path

#### Scenario: File in a mount

- **WHEN** the page embeds `../assets/.remote/logseq-encode-garden/GitP___A___Session___26___11___01-Sun___Asset___Audio___Full.mp3`, the file is absent, and `asset-mounts.toml` declares that folder with `public = "https://s3.us-east-005.backblazeb2.com/logseq-encode-garden"`
- **THEN** `recording` is `https://s3.us-east-005.backblazeb2.com/logseq-encode-garden/GitP___A___Session___26___11___01-Sun___Asset___Audio___Full.mp3`

#### Scenario: File on disk inside a mount

- **WHEN** that file exists on disk as well
- **THEN** `recording` is the file's absolute path

#### Scenario: Missing file tracked by DVC

- **WHEN** the file is absent, its `.dvc` file is present, and no mount with a `public` URL holds it
- **THEN** the command answers an error that names the file and says `dvc pull` fetches it

### Requirement: Play the episode from Neovim

When a garden turns on `podcast-episode`, the Neovim part SHALL map `<localleader>e` in that garden's buffers, with the which-key name `Play episode from here`, and `:Lsg episode` SHALL do the same. Each SHALL ask `lsg.podcastEpisode` for the cursor and play the answer's recording from its `seconds` in mpv, with no window, and SHALL notify the episode, the chapter's title and the time. The part SHALL name its mpv socket with Neovim's process id, so each Neovim controls only its own player. While an mpv the part started runs the same recording, playing or paused, a press SHALL seek it and resume it; a press for another recording SHALL close that mpv and start one for the other. `:Lsg episode pause` SHALL pause or resume the player and `:Lsg episode stop` SHALL close it; with no player running, each SHALL say that no episode is playing. When mpv exits with an error before playing, the part SHALL say that mpv could not load the recording and name it. The part SHALL close its mpv when Neovim exits. When the server answers an error, the part SHALL show its message and start nothing.

#### Scenario: Play from a chapter

- **WHEN** the person presses `<localleader>e` on `### 18:17 Enter Microfreak/Preset/260 8bitfi`
- **THEN** mpv plays the recording from 18:17 and Neovim notifies the chapter and 18:17

#### Scenario: Seek the playing recording

- **WHEN** the recording plays and the person presses `<localleader>e` on the bullet starting `05:15 - the bass comes in`
- **THEN** the same mpv process plays from 5:15

#### Scenario: Another episode

- **WHEN** one episode plays and the person presses `<localleader>e` in another episode's page
- **THEN** the first mpv closes and one mpv plays the other recording

#### Scenario: Pause and stop

- **WHEN** the person runs `:Lsg episode pause`, then `:Lsg episode pause`, then `:Lsg episode stop`
- **THEN** the recording pauses, resumes, and its mpv closes

#### Scenario: Plugin off

- **WHEN** the garden's `:lsg/plugins` lacks `:podcast-episode`
- **THEN** the buffer has no `<localleader>e`, and `:Lsg episode` shows the server's error

### Requirement: Play without mpv

When `mpv` is not on `PATH`, the Neovim part SHALL open an `https` recording with `vim.ui.open` at `<url>#t=<seconds>` and SHALL say that mpv keeps the player under Neovim's control. For a recording on disk it SHALL say that mpv is needed to start at a time and SHALL play nothing. `:checkhealth lsg` SHALL report whether `mpv` is on `PATH` for each garden that turns on `podcast-episode`.

#### Scenario: Stream without mpv

- **WHEN** `mpv` is missing and the recording is an `https` URL
- **THEN** Neovim opens the URL with `#t=1097` for a chapter at 18:17

#### Scenario: File without mpv

- **WHEN** `mpv` is missing and the recording is a file on disk
- **THEN** Neovim says that mpv is needed and opens nothing

#### Scenario: Health

- **WHEN** a garden turns on `podcast-episode` and `mpv` is missing
- **THEN** `:checkhealth lsg` warns that `podcast-episode` needs mpv to play from a time
