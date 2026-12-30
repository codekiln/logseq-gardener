## ADDED Requirements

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
