## ADDED Requirements

### Requirement: Paste a video or tweet URL as an embed

In a Logseq graph buffer, when a person puts or pastes text that is a video URL or a tweet URL, with nothing selected, the plugin SHALL write the embed Logseq 0.10.15 writes, in one change:

- `{{video url}}` for a URL that one of Logseq's YouTube, Loom, Vimeo or Bilibili patterns matches;
- `{{twitter url}}` for a URL that starts with `https://twitter.com` or `https://x.com`.

The text SHALL be one line that starts with `http://` or `https://`, which Logseq's `url?` test needs, and the match SHALL be case-sensitive, as Logseq's is. Every other text SHALL go in as Neovim puts it.

The rule SHALL apply to `p` and `P` in Normal mode with a characterwise register, in a Markdown buffer of a garden while the `editing` option is on, leaving the register as it was, with a count putting the embed that many times and `.` repeating the put. It SHALL also apply to a paste of one line through `vim.paste`, which the terminal's paste reaches, in Insert, Normal or Replace mode, in a buffer the `logseq_gardener` client is attached to, while the `paste_link` option is on, as it is by default; a paste into the command line SHALL stay as it is. `paste_link = false` turns off the terminal's paste only, not `p` and `P`. A `p` or `P` with a linewise or blockwise register SHALL do what it did before.

Logseq 0.10.15 does this in `wrap-macro-url` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L49-L57)), called from `paste-copied-text` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L164-L166)), and matches a video with `get-matched-video` ([text.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L12-L23)). The embed is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A YouTube URL put with p

- **WHEN** a line reads `- Watch` and a space, register `a` holds `https://www.youtube.com/watch?v=dQw4w9WgXcQ`, and the person presses `"ap` on the last character
- **THEN** the line reads `- Watch {{video https://www.youtube.com/watch?v=dQw4w9WgXcQ}}`
- **AND** register `a` still holds the bare URL

#### Scenario: An X URL put with P

- **WHEN** a line reads `- See it`, the register holds `https://x.com/logseq/status/1`, and the person presses `P` on `i`
- **THEN** the line reads `- See {{twitter https://x.com/logseq/status/1}}it`

#### Scenario: The terminal's paste

- **WHEN** the person is in Insert mode at the end of `- Watch` and a space, and the terminal pastes `https://youtu.be/dQw4w9WgXcQ` through `vim.paste`
- **THEN** the line reads `- Watch {{video https://youtu.be/dQw4w9WgXcQ}}`

#### Scenario: Repeat and undo

- **WHEN** the person puts a tweet URL with `p` and presses `.`
- **THEN** the line holds the embed twice
- **AND** `u` removes one put at a time

#### Scenario: A URL Logseq does not wrap

- **WHEN** the register holds `https://example.com` or `youtube.com/watch?v=dQw4w9WgXcQ`, and the person presses `p`
- **THEN** the text goes in as written

#### Scenario: A linewise register

- **WHEN** the register holds a video URL as a whole line, and the person presses `p`
- **THEN** the URL goes in on a new line, as before
