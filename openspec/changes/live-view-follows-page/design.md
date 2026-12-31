## Context

The live view ([`openspec/changes/archive/2026-12-30-live-web-view/design.md`](../archive/2026-12-30-live-web-view/design.md)) runs inside `lsg lsp` and shows one page per browser tab, chosen by `\V`. Its design left following Neovim out on purpose. Each tab keeps a server-sent event stream open for its page's route, and the site thread sends updates to the streams of that route.

The language server hears `didOpen`, `didChange` and `didClose`, but no message says which buffer is on screen: Neovim opens a buffer once and keeps it open while the person moves between buffers. Only the editor knows which buffer the person entered. Several Neovims can share one `lsg lsp` ([Issue #1936](https://github.com/codekiln/logseq-gardener/issues/1936)), so the server has to choose whose switches move the browser.

Options weighed for who leads when Neovims share a server:

- **The Neovim that last pressed `\V`.** The person who opened the browser is the one looking at it; pressing `\V` in another Neovim hands the browser over. One rule, no setting.
- **Any Neovim.** The browser jumps whenever any Neovim switches buffers, including one in another tmux window the person isn't looking at.
- **A browser per Neovim.** Each tab follows the Neovim that opened it. Closer to ideal, but a tab reached by following a link in the browser has no Neovim, and a tab would need an owner kept across navigation. More state for a rare case.

## Goals / Non-Goals

**Goals:**

- The browser shows the page of the buffer the person enters in Neovim, within a moment, without `\V`.
- A non-garden buffer leaves the browser alone.
- A switch to keep the browser where it is, reached the way LazyVim's own display switches are.
- A channel from Neovim to the view that [Issue #2166](https://github.com/codekiln/logseq-gardener/issues/2166) can reuse to keep the block under the cursor in view.

**Non-Goals:**

- Following the cursor inside a page. [Issue #2166](https://github.com/codekiln/logseq-gardener/issues/2166) builds it on this channel.
- The other direction: a link clicked in the browser opening the page in Neovim.
- A browser per Neovim, as the Context explains.

## Decisions

### Neovim sends `lsg.liveFollow` on `BufEnter`

The plugin sends a `workspace/executeCommand` with the buffer's URI when the person enters a buffer that `lsg lsp` is attached to, and also on `LspAttach` when the attached buffer is the current one, because a newly opened file's client attaches after its `BufEnter`. A command rather than a custom notification, because commands are listed in the server's capabilities and the plugin already checks a command with `server.offers` before sending it, so an older `lsg` simply gets nothing. The plugin sends only after this Neovim has opened the view with `:Lsg live`, so a Neovim that never opened the browser costs the server nothing.

Alternative considered: the server guesses the current page from the latest `didOpen` or `didChange`. Rejected: switching back to a buffer already open sends neither.

### The Neovim that last pressed `\V` leads

The view remembers the editor session that last sent `lsg.liveView` and ignores `lsg.liveFollow` from any other. See the Context for the options. This follows [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md): no setting to choose a leader, and the key the person already uses to open the browser is the key that hands it over.

### Every tab of the view follows, by opening the new page

The site thread resolves the file to its route as it does for `\V`, and sends `{ "follow": "/route" }` on every stream whose route differs. The browser opens the route with `location.assign`, so the new page loads with its own scripts, plugins and event stream, and the browser's Back button returns to the page before. A tab where the person has a block editor open stays put, so a switch in Neovim never throws away text typed in the browser. A file that is not a page the view publishes sends nothing.

Alternative considered: swap `<main>` in place over the existing stream. Rejected: a page's head carries its own plugin metadata and settings, and replacing them in place would repeat what a page load already does.

### `live_follow` and `<leader>uV`

Following is on by default, because the epic asks for the two views kept in step and a person who opened the browser beside Neovim expects it to keep up. Per [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md), a display switch is a `setup()` option plus a `Snacks.toggle` with an `lsg_` id and a buffer-local `<leader>u` key. `V` matches `\V`, the key that opens the live view; LazyVim and its extras leave `<leader>uV` free. Turning the switch on sends the current buffer, so the browser catches up at once.

### Logseq parity rule

Following opens the route the view already gives the file, so it adds or hides no page; the page cases of `.claude/rules/logseq-parity.md` follow the live-page-preview specification. Logseq 0.10.15 has no outside editor; its main view always shows the page being edited, and following matches that.

## Risks / Trade-offs

- [Moving quickly through buffers, such as with `:bnext` held down, sends a follow for each, and the browser loads each page.] → Each load is a page the view already renders in milliseconds; the browser keeps only the last. No debounce until a measurement shows a need.
- [A tab the person navigated in the browser jumps when Neovim switches buffers.] → That is following; `<leader>uV` turns it off.
- [The leader is the last `\V`, so a second Neovim that pressed `\V` once keeps the browser until the first presses `\V` again.] → The How To says so.

## Migration Plan

No migration. A person with an older `lsg` gets no following, because the plugin checks that the server offers `lsg.liveFollow`.
