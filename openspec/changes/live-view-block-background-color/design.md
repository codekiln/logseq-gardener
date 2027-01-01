**Decision:** The site's renderer reads `background-color::` into each outline block and draws it on the element that holds the block's first line, as Logseq does, so the published site and the live view both show it. The live view's block menus get Logseq's color row above the heading row, and each swatch sends a new edit action, `background-color`, that `lsg lsp` applies to every selected block in one edit, the way the fold action writes `collapsed::`.

## Context

Logseq 0.10.15 draws a block's color in `block-title` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1947-L1974)): the element for the first line, `span.inline` or `h1` to `h6`, gets the class `px-1 with-bg-color` and a `background-color` style. A built-in color becomes `var(--ls-highlight-color-<color>)`, which Logseq's classic theme sets to Radix step 5 of that hue ([`vars-classic.css`](https://github.com/logseq/logseq/blob/0.10.15/packages/ui/src/vars-classic.css#L19-L25)); any other value is used as written, with white text. The graph parser keeps the value as a string ([`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L72)) and hides it in the editor.

Both block menus start with `ui/menu-background-color`, then `ui/menu-heading` ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)). A swatch calls `set-block-property!` or `batch-add-block-property!` with `:background-color`; the Remove button calls the matching remove.

`lsg`'s outline reads `heading::` and `collapsed::` into `OutlineBlock`, and `render.rs` draws each block's first line in `heading_content`. The live view's edit request already has a `heading` action with a value ([PR #2376](https://github.com/codekiln/logseq-gardener/pull/2376)) and a fold action that writes a property on several blocks with `blocks::fold_all`.

## Goals / Non-Goals

**Goals:**

- A block Logseq shows in a color shows in the same color on the site and in the live view, in both themes, and a garden's `custom.css` can change the colors through the same `--ls-highlight-color-*` variables Logseq uses.
- A Logseq user finds the color row where Logseq has it, and each button writes the text Logseq writes.
- Coloring several selected blocks is one undo step in Neovim.

**Non-Goals:**

- Hiding `background-color::` in the live view's block editor. The editor shows `heading::` the same way today; hiding built-in properties there is a change of its own.
- The color of a block drawn inside a block reference or an embed's title line. Logseq draws it there too; the outline block is where people see it first, and references can follow.
- Org-mode pages. The live view edits Markdown pages, as the rest of the block menu does.

## Decisions

### Read the color into the outline, draw it in `heading_content`

`OutlineBlock` gets `background_color: Option<String>`, read in any letter case, as `heading` is. `heading_content` takes the color and puts `class="with-bg-color"` and the style on the `<hN>` it already writes, or wraps the line in `<span class="inline with-bg-color">` when the block is no heading. When the drawn line holds a `<div>`, as an embed or a video draws one, the wrapper is a `<div>` too, so the HTML stays valid. Drawing the color on the whole `<li>` was rejected: Logseq colors only the first line, and a colored `<li>` would also color the block's children.

### Keep a value from adding other style properties

Logseq passes the value to React's style object, where it stays one property value. A string in an HTML `style` attribute could add other properties, so the renderer drops a value that holds `;`, `{`, `}`, `\`, a quote, `<`, `>` or a control character, none of which a CSS color needs. Values such as `#533e7d` or `rgb(1 2 3 / 50%)` are drawn as written.

### Carry each color's light and dark values in the block's style

A built-in color draws `var(--ls-highlight-color-<color>,light-dark(<light>,<dark>))`, with the Radix step 5 values Logseq's classic theme uses. `light-dark()` follows the `color-scheme` the site's theme sets, and naming the variable as Logseq does lets a garden's `custom.css` written for Logseq change it. Defining the variables in the site's stylesheet was rejected: every page carries that stylesheet in its first paint, and the rules grew the largest page past the site's size budget in `docs/parity/budgets.toml`, while a page without a colored block needs none of them. For the same reason Logseq's `px-1` padding goes in the style too.

### One `background-color` action with the color in the request

The edit request takes `action: "background-color"` with `color`: one of the seven or `none`. Other values are refused, because the menu offers only those; a garden can still write any value by hand. The server sets the property with a new `blocks::color_all`, built like `fold_all`: it replaces the block's `background-color::` line, adds one after the block's last property line, or removes it. When nothing changes, the existing no-change path answers `landed`.

### Show the row as swatches, reachable from the keyboard

Each swatch is a button showing a small square of the color, with Logseq's English title as its tooltip and label, and Remove background shows `-` as Logseq does. The swatches use Tailwind's 500 shades, as Logseq's `--color-<color>-500` does. The row works with the keys like the heading row: one stop for `Up` and `Down`, `Left` and `Right` inside it. The menu still opens with focus on its first item, so `Enter` at once changes nothing.

### Logseq parity rule

The property draws no page and the row edits blocks of a page the view already shows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [Other pull requests change the same block menu, such as the template item of #2374.] → The color row is a separate function placed before the heading row, and the server action is a separate branch, so merges touch few shared lines.
- [A browser older than `light-dark()`, such as Safari before 17.5, draws no built-in color.] → The block's text still shows; only its background is missing.
- [A value that Logseq would draw but that holds a dropped character, such as a CSS `var(--x;)`, draws no color.] → No CSS color needs those characters.
