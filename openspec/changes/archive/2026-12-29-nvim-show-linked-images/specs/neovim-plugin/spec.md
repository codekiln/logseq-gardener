## ADDED Requirements

### Requirement: Show a linked image in the page

In a Logseq graph buffer, the plugin SHALL ask snacks.nvim's image module to draw each image that a Markdown image link `![label](path)` names, under the link, as Logseq 0.10.15 shows the image in place of a link that starts with `!` ([`block.cljs` show-link?](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L989-L1011), [`image-link`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L432-L458)). It SHALL do so with no setup beyond the plugin's own, while the `images` option is true, which is the default. It SHALL draw nothing when `images` is false, when snacks.nvim is not installed, or when the reader's snacks.nvim config sets `image.enabled = false`; the link then stays text, and `gx` still opens the image.

A link to a file in the graph's `assets/` folder, written `../assets/name`, `./assets/name`, `/assets/name` or `assets/name`, SHALL find `name` in the `assets/` folder at the graph's root, as Logseq 0.10.15 joins such a link to the graph's folder ([`make-asset-url`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1456-L1476), [`local-asset?`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L18-L21)). This holds in a page, in a journal and in the Journals view. Any other link, such as an `https://` URL, SHALL be left to snacks.nvim to find.

The image depends on the file the link names, not on which page holds the link, so the page cases that decide which pages `lsg` knows reduce to which buffer holds the link: a page with a file, a journal with a file and a new page buffer with no file each sit in the graph, and their links find `assets/` at the graph's root. A page that only a link, tag or property names, an alias, a namespace parent with no file, a journal with no file, a hidden page and the pages Logseq creates in every graph have no text of their own until a buffer opens them, and that buffer follows the same rule. The letter case of a page name plays no part.

#### Scenario: An image in a page

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png)` and `assets/cake.png` exists, in a terminal that draws images
- **THEN** snacks.nvim draws `assets/cake.png` under the link in the page's window

#### Scenario: An image in the Journals view

- **WHEN** the 2026-12-28 journal holds `- ![cake](../assets/cake.png)` and `\ja` opens the Journals view
- **THEN** snacks.nvim draws the graph's `assets/cake.png` under the link in the view

#### Scenario: A link written without `../`

- **WHEN** a page holds `- ![cake](assets/cake.png)`
- **THEN** snacks.nvim draws the graph's `assets/cake.png`, as Logseq does

#### Scenario: Images turned off

- **WHEN** the reader calls `require("lsg").setup({ images = false })` and opens `pages/Recipes.md`
- **THEN** the plugin asks snacks.nvim to draw nothing, and the link shows as text

#### Scenario: Without snacks.nvim

- **WHEN** snacks.nvim is not installed and `pages/Recipes.md` holds an image link
- **THEN** the page opens with no error and the link shows as text

### Requirement: Report whether the terminal draws images

`:checkhealth lsg` SHALL say whether snacks.nvim is installed and whether the terminal draws images, as snacks.nvim detects it. When the terminal can't, it SHALL say that image links stay text and that `gx` opens the image, and point to `:checkhealth snacks` for the terminals snacks.nvim supports.

#### Scenario: A terminal that can't draw images

- **WHEN** `:checkhealth lsg` runs in a terminal that snacks.nvim finds no image support in
- **THEN** the report warns that image links show as text and suggests `gx` and `:checkhealth snacks`
