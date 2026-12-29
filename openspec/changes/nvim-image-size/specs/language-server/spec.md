## ADDED Requirements

### Requirement: Write an image's size

`lsg lsp` SHALL offer the command `lsg.resizeImage`, which takes a text document, a position, and either a `width` and a `height` in pixels or neither. It SHALL find the Markdown image link `![label](target)` whose text, with any `{…}` written right after it, holds the position. With a width and a height, it SHALL write the size after the link as Logseq 0.10.15's `resize-image!` does: it merges the size into the map already there and writes the map back as ClojureScript prints it ([`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844)). A map with `:height` and `:width` keeps its order and gets the new values; other keys stay as written; a link with no map gets `{:height H, :width W}`, the order Logseq's saved sizes show. Without a width and height, it SHALL take `:height` and `:width` out of the map, and take the map away when nothing is left. It SHALL send the edit with `workspace/applyEdit` and answer with the size written, or `null` when it took the size away.

The command SHALL refuse, with a message the editor shows, a position that holds no image link, a document outside the garden, and a map it can't read as keys and values, such as `{:a {:b 1}, :width 3}`, which the parser ends at the first `}`, so no key is lost. The command works on any image link, whether its target is in `assets/` or a URL, as Logseq resizes both. A link inside a code span or a code block is text, not an image, and SHALL be refused.

The command acts on a position in a document, not on a page name, so the page cases that decide which pages `lsg` knows do not apply: a page, a journal, a page with no file yet and a hidden page each answer the same way when their document holds the link.

#### Scenario: Resize an image with no saved size

- **WHEN** `pages/Recipes.md` holds `- ![cake](../assets/cake.png)` and the client runs `lsg.resizeImage` with a position inside the link, width 400 and height 300
- **THEN** the line becomes `- ![cake](../assets/cake.png){:height 300, :width 400}` and the answer is `{"width": 400, "height": 300}`

#### Scenario: Resize an image with a saved size

- **WHEN** the line is `- ![cake](../assets/cake.png){:height 331, :width 397}` and the client sends width 500 and height 417 with the position on the `{`
- **THEN** the line becomes `- ![cake](../assets/cake.png){:height 417, :width 500}`

#### Scenario: Keep other keys

- **WHEN** the line is `- ![cake](https://example.com/cake.png){:width 397, :title "Cake"}` and the client sends width 200 and height 150
- **THEN** the line becomes `- ![cake](https://example.com/cake.png){:width 200, :title "Cake", :height 150}`

#### Scenario: Take the size away

- **WHEN** the line is `- ![cake](../assets/cake.png){:height 331, :width 397}` and the client sends no width and height
- **THEN** the line becomes `- ![cake](../assets/cake.png)` and the answer is `null`

#### Scenario: No image at the position

- **WHEN** the position is on `[[Cake]]` or on a link with no `!`, such as `[paper](../assets/paper.pdf)`
- **THEN** the command changes nothing and answers with an error that says no image is there
