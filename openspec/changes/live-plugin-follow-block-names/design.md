## Decision

The live view's server follows a block name without a `uuid` from an older page version to the current one, through the lines each change since touched, and answers `stale` only when a change touched the named block's own lines. Plugins keep calling `host.edit`, `host.text` and the property calls one block at a time, as in Logseq.

## Context

A name is `{ uuid, line, version }`: the block's first line, counted from 1, in a page version the live view numbers itself. Today the host settles a name from an older version as `stale` in the browser, so no edit can overwrite typing that came after the plugin read the block. The price is that a plugin can make only one edit per name set: a palette command run on two selected blocks changes the first, and the second name is then one version behind. [Issue #2364](https://github.com/codekiln/logseq-gardener/issues/2364) found this while trying a command that set `type:: book` on two blocks.

Logseq 0.10.15 names every block by a uuid that survives edits, so `logseq.Editor.upsertBlockProperty(uuid, …)` works on each block of a list in turn ([`api.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L603-L673)).

The issue offered two ways:

| | Follow names through later changes | A batch form of each call |
|---|---|---|
| Plugin code | The same loop as a Logseq plugin | A new call shape that Logseq plugins don't use |
| Other work between calls | Works, such as reading another page between edits | Only edits sent together in one request |
| Safety | Stale when the block's own lines changed | Stale when anything changed, as today |
| Size | Server keeps which lines recent changes touched, per page | New request shape for edit, text and each property call |

Following wins on parity and on the plugin's code. Its cost is a small history in the server and a rule for when a change touches a block.

## Goals / Non-Goals

**Goals:**

- A palette command can change each selected block in turn, awaiting each call.
- A name still goes stale when someone changed that block, so a plugin never overwrites typing.

**Non-Goals:**

- Following names in the browser's own block editor and menus, which send the version they show and wait for the redraw. They could use the same history later.

## Decisions

### Follow in the server, not the browser

The server sees every change to the page before the browser does. A landed edit answers with a version the browser may not have drawn yet, so a browser-side map would have to wait for the redraw, and a redraw that replaces the whole `<main>` loses which element was which. The server has the buffer text before each change, which it needs to tell which block a change touched.

### When a change touches a block

For each change Neovim sends, the server takes the lines the change's range covers, compares them before and after the change line by line, as it already compares texts to plan an edit (`blocks::change`), and records a step:

- The touched lines are the whole lines that differ inside the range. Comparing the lines matters: a try in real Neovim showed it reports a property line added after a block as a change that replaces the next block's first line with the property line and that same first line, which a step read from the range alone would mark as touched. Comparing only inside the range matters too: across the whole text, removing a block would hand its name to a later block with the same text, such as another empty bullet, and a `remove` with that name would take the wrong block.
- When the change adds or removes lines right after a block, that block counts as touched too, unless its own text is the same after the change, as when a child is added under it. A continuation line typed there extends the block above.
- The step marks as touched every block whose own lines include a touched line: from the first line of the block that holds the first touched line, to the last touched line.
- Lines after the change move by the lines it writes less the lines it replaced.

A name is stale after a step when its line falls in the touched range, and moves otherwise. Only the named block's own lines count, so a child changed under it leaves the name usable, as the block's own text is what `host.edit` replaces. A change with no range, which replaces the whole buffer, ends the history. After following, the server checks that the line still starts a block, since a code fence opened in a block above can take in the lines below it.

### Keep a short history, per page

`PageVersion` gains the steps of its most recent versions, up to a fixed limit. The server computes a change's steps when Neovim's change arrives, as it applies the change, and files them under the new version when it draws that version. A version drawn from another editor, from a newly opened buffer, or after the page was closed starts the history over, because its text did not come from the previous version by those changes. A name older than the history answers `stale`.

### Ask the server to follow with a flag

The edit request and the block text request take `follow: true`. Only the plugin host sends it, so the block editor, the menus and fold keep today's behavior. `host.remove` leaves it off: a removal takes the block's children too, and following protects only the block's own lines, so a name from an older version stays stale for a removal, as before. With the flag, the server follows the name before it looks up the editor behind the page. The block text answer gains the `line` and `version` it read, which `host.text` returns as the name.

## Risks / Trade-offs

- [A change the rule misjudges could let an edit overwrite text] → The rule marks whole blocks from the first touched line, and the block above a change unless its own text stayed the same. Unit tests cover typing in the block, appending a continuation line, adding a child, adding blocks above and below, a removed block with the same text as another, a code fence, and a page without a final newline. A review fuzzed the rule with random pages and edits and found no block that followed with changed own text.
- [Memory for the history] → Steps are a few numbers each, kept for a limited number of versions per page, and dropped when the page is drawn from another editor.
- [Time for each keystroke] → Each change compares the page's text before and after, once per change Neovim sends. The server already indexes the whole buffer after each change, so this adds work of the same size.
- [The browser test can't drive Neovim typing] → The Rust unit tests cover the touch rule; the browser test covers the two-block command.
