## ADDED Requirements

### Requirement: Paste a URL over a selection to make a Markdown link

In a buffer the `logseq_gardener` client is attached to, when a person pastes over a characterwise selection on one line, the plugin SHALL write a Markdown link in one change, as Logseq 0.10.15 does, leaving any spaces at either end of the selection outside the link:

- pasting a URL over selected text that is not a URL SHALL write `[text](url)`;
- pasting one line of text that is not a URL over a selected URL SHALL write `[text](url)`.

A URL here is one line with no spaces that starts with `http://`, `https://`, `ftp://`, `ws://`, `wss://` or `file://`, the schemes whose URLs have an origin in Electron's Chromium, which is Logseq's test. The paste SHALL replace the selection as Neovim does, with no link, when both the pasted text and the selection are URLs, when either is a URL and the selection lies inside a Markdown link already on the line, when the pasted text has more than one line, and when the selection is linewise, blockwise or over more than one line. After a link is written the cursor SHALL be on its closing `)` in Normal mode.

The rule SHALL apply to a paste through `vim.paste`, which the terminal's paste reaches, while the `paste_link` option is on, as it is by default, and to the `paste` and `paste_before` keys, `p` and `P` in visual mode by default, with a characterwise register and no count. Every other `p` or `P` SHALL run the visual-mode mapping that the key had outside the buffer, such as yanky.nvim's, or Vim's own key when it had none, with the same register and count.

Logseq 0.10.15 does this in `paste-copied-text` ([paste.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L118-L146)), trims the selection in `get-selection-and-format` ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L106-L129)), with `html-link-format!` ([editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L170-L199)) and tests a URL with `url?` ([util.cljs](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util.cljs#L82-L91)). The link is plain text and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A URL pasted over text

- **WHEN** a line reads `- Read the guide today`, the `+` register holds `https://example.com`, and the person selects `the guide` with `v` and presses `p`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: Text pasted over a URL

- **WHEN** a line reads `- See https://example.com now`, the register holds `Example`, and the person selects the URL and presses `p`
- **THEN** the line reads `- See [Example](https://example.com) now`

#### Scenario: The terminal's paste

- **WHEN** the person selects `the guide` and the terminal pastes `https://example.com` through `vim.paste`
- **THEN** the line reads `- Read [the guide](https://example.com) today`

#### Scenario: Spaces at the ends of the selection

- **WHEN** the person selects `the ` with `vaw` in `- Read the guide today` and pastes `https://example.com`
- **THEN** the line reads `- Read [the](https://example.com) guide today`

#### Scenario: A URL pasted over a URL

- **WHEN** the person selects `https://a.example` and pastes `https://b.example`
- **THEN** the selection is replaced by `https://b.example`

#### Scenario: A URL pasted inside a link

- **WHEN** a line reads `- [old](https://a.example)`, and the person selects `old` and pastes `https://b.example`
- **THEN** the line reads `- [https://b.example](https://a.example)`, as Neovim's paste writes it

#### Scenario: Ordinary text

- **WHEN** the person selects `the guide` and presses `p` with `book` in the register
- **THEN** the line reads `- Read book today`, as before

#### Scenario: One undo

- **WHEN** the person pastes a URL over `the guide` and presses `u`
- **THEN** the line reads `- Read the guide today`

#### Scenario: The person's own p mapping

- **WHEN** another plugin maps `p` in visual mode and the person presses `p` over text with `book` in the register
- **THEN** that plugin's mapping runs
