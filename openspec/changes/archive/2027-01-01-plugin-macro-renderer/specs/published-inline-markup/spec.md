## MODIFIED Requirements

### Requirement: Show unknown macros as warnings

The publisher SHALL render a macro it has no handler for as `span.warning` with title `Unsupported macro name: <name>` and text `{{<name> <arguments joined by ", ">}}`, in Logseq's warning colours for the active theme with `.1em .4em` padding, and SHALL keep the build diagnostic. `{{renderer …}}` SHALL render as an empty `span.lsg-renderer` whose `data-lsg-renderer` attribute holds the macro's arguments as a JSON list of trimmed strings, the renderer's name first, with no build diagnostic, as Logseq 0.10.15 draws an empty slot for plugins ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1533-L1536)); inside a block reference's link or a breadcrumb it SHALL render nothing. The macros `video`, `youtube`, `vimeo`, `bilibili` and `youtube-timestamp` SHALL render as published media embeds. The macro `query` SHALL render as a published query. The macros `cards` and `cloze` SHALL render as published flashcards. The macros `embed`, `namespace` and `tweet` SHALL keep their current rendering until the issues that own them change it.

#### Scenario: Unknown macro
- **WHEN** a page contains `{{pdf x}}`
- **THEN** the page shows a warning chip with text `{{pdf x}}` and title `Unsupported macro name: pdf`

#### Scenario: Owned macro
- **WHEN** a page contains `{{tweet https://twitter.com/x/status/1}}`
- **THEN** it renders as it does today

#### Scenario: Media macro
- **WHEN** a page contains `{{vimeo https://vimeo.com/76979871}}`
- **THEN** it renders a video player area and no warning chip

#### Scenario: Query macro
- **WHEN** a page contains `{{query (todo now)}}`
- **THEN** it renders a query box and no literal `{{query`

#### Scenario: Cards macro
- **WHEN** a page contains `{{cards [[yazi]]}}`
- **THEN** it renders a deck widget and no literal `{{cards`

#### Scenario: Renderer macro
- **WHEN** a page contains `{{renderer :kanban, todo}}`
- **THEN** it renders `<span class="lsg-renderer" data-lsg-renderer="[&quot;:kanban&quot;,&quot;todo&quot;]"></span>`, no warning chip and no literal `{{renderer`, and the build reports no diagnostic for it
