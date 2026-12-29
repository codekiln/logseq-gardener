## ADDED Requirements

### Requirement: Open a PDF highlight at its page with gx

In a Logseq graph buffer, the plugin SHALL map `gx` in Normal mode, the `open_link` key, to open each link under the cursor as Neovim's own `gx` does, except a `file:` URI of a `.pdf` file followed by `#page=<n>`, such as the server's link for a PDF highlight. For that link the plugin SHALL start a PDF reader at page `<n>`:

- the command the `pdf_reader` option gives, a list of arguments in which `{file}` becomes the PDF's path and `{page}` the page number; or, when the option is unset,
- on Linux, the reader that `xdg-mime query default application/pdf` names, when it is one the plugin knows, with that reader's page flag: Papers, Evince, zathura, Okular, sioyek, or Firefox, Chromium or Google Chrome given the `#page` URI.

When the cursor is also on another of the server's links, such as a link to a file in the highlight's text, `gx` SHALL open that link alone.

When no reader is found, the plugin SHALL open the PDF with `vim.ui.open` and notify `Opened <file name>; the highlight is on page <n>`. Setting `keys.open_link = false` SHALL leave Neovim's own `gx`.

#### Scenario: gx on a highlight in Papers

- **WHEN** the desktop's PDF reader is Papers and the cursor is on a highlight block whose link targets `file:///g/assets/paper.pdf#page=3`, and the reader presses `gx`
- **THEN** the plugin runs `papers --page-index=3 /g/assets/paper.pdf`

#### Scenario: A reader the plugin doesn't know

- **WHEN** the default PDF reader is unknown and the reader presses `gx` on the same link
- **THEN** the PDF opens with `vim.ui.open` and a notice says the highlight is on page 3

#### Scenario: pdf_reader set

- **WHEN** `pdf_reader = { "zathura", "-P", "{page}", "{file}" }` and the reader presses `gx` on the same link
- **THEN** the plugin runs `zathura -P 3 /g/assets/paper.pdf`

#### Scenario: Any other link

- **WHEN** the reader presses `gx` on a link to a web page or to an image in `assets/`
- **THEN** the link opens with `vim.ui.open`, as with Neovim's own `gx`

#### Scenario: A link in a highlight's text

- **WHEN** a highlight block reads `- Read [the paper](../assets/paper.pdf) again` and the reader presses `gx` with the cursor on `the paper`
- **THEN** the plugin opens `assets/paper.pdf` with `vim.ui.open`, and starts no reader at the highlight's page
