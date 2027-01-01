## ADDED Requirements

### Requirement: Draw a block's background color

The site SHALL draw a block's `background-color::` property behind the block's first line, as Logseq 0.10.15's `block-title` draws it ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1947-L1974)), on the element that holds the line's text and with the class `with-bg-color`:

- a value that is one of Logseq's built-in colors, `yellow`, `red`, `pink`, `green`, `blue`, `purple` or `gray` ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/ui.cljs#L59-L66)), SHALL draw `var(--ls-highlight-color-<color>)`, falling back to Logseq's light and dark values for that color through `light-dark()`, so the color follows the site's theme and a garden's `custom.css` can set the variable;
- any other value SHALL be drawn as written, with white text, as Logseq draws it. A value that holds `;`, `{`, `}`, `\`, a quote, `<`, `>` or a control character SHALL draw no color, so the value can't add other style properties.

The property key is read in any letter case. `background_color::` draws nothing, as Logseq reads only `:background-color`. The property draws no page, so the page cases of Logseq parity don't apply.

#### Scenario: A built-in color

- **WHEN** a block holds `- Buy milk` with `background-color:: yellow`
- **THEN** the block's text is inside an element with class `with-bg-color` and style `background-color:var(--ls-highlight-color-yellow,light-dark(#fef2a4,#3e3000))`

#### Scenario: A color written as a hex value

- **WHEN** a block holds `background-color:: #533e7d`
- **THEN** the element's style is `background-color:#533e7d;color:white`

#### Scenario: A heading with a color

- **WHEN** a block holds `- ## Plan` with `background-color:: blue`
- **THEN** the `<h2>` element carries the class and the style

#### Scenario: A value that is not a color

- **WHEN** a block holds `background-color:: red;position:fixed`
- **THEN** the block draws no background color
