## ADDED Requirements

### Requirement: Moving a block from a plugin

In the live web view, the host SHALL provide `host.moveBlock(src, target, options)`, which asks the editor to move the block `src` names, with all its children, next to or under the block `target` names, as Logseq 0.10.15's `logseq.Editor.moveBlock` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L686-L700), [dnd.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)), and returns a promise. `src` and `target` SHALL each be a uuid or a name `host.block` returns. The block SHALL go right before the target, at its level, when `options.before` is true, whether or not the target is the first block in its list; as the target's first child when only `options.children` is true; and after the target and its children, at the target's level, otherwise. The move SHALL be one edit of the Neovim buffer, the `drop` edit the live view's drag sends, so one undo in Neovim puts the block back; each moved line SHALL keep its indentation relative to the block, and the buffer SHALL stay unsaved. The server SHALL follow each name from an older version to the page's latest version, as for `host.edit`, and the promise SHALL settle with `{ landed: false, reason: "stale" }` without asking Neovim when either name is stale. When the target is the block or inside it, nothing SHALL move, Neovim SHALL receive no request, and the promise SHALL settle with `landed: true`, as Logseq does nothing then. When a uuid names no block on the page the live view shows, such as a block on another page, nothing SHALL move, the host SHALL log a warning under the plugin's id, and the promise SHALL settle with `{ landed: false, reason: "refused" }`. The host SHALL settle `refused` and `timeout` as for `host.edit`. When the editor's next change shows the move, the promise SHALL settle with `{ landed: true, block }`, where `block` names the moved block at its new line in the version that holds it. A published site's host SHALL NOT provide `moveBlock`.

Moving a block decides no page that `lsg` knows, so the page cases of Logseq parity don't apply.

#### Scenario: Move a block before another

- **WHEN** the page holds `- a`, `- b` with the child `b1`, and `- c`, and a plugin calls `host.moveBlock` with c's name, a's name and `{ before: true }`
- **THEN** the buffer holds `- c`, `- a`, `- b` and `b1`, unsaved, and the promise settles with `landed: true` and c's name at line 1

#### Scenario: Before a block that is not the first in its list

- **WHEN** a plugin calls `host.moveBlock` with `{ before: true }` and a target that has a sibling above it
- **THEN** the block sits right before the target, after the sibling and its children, at the target's level

#### Scenario: Move a block to be a first child

- **WHEN** a plugin calls `host.moveBlock` with c's name, b's name and `{ children: true }`, and b has the child `b1`
- **THEN** c is b's first child, before `b1`, at `b1`'s indentation

#### Scenario: Move a block after another and its children

- **WHEN** a plugin calls `host.moveBlock` with a's name and b's name and no options, and b has children
- **THEN** a follows b's last child, at b's level, in one edit

#### Scenario: A target inside the moved block

- **WHEN** a plugin calls `host.moveBlock` with b's name and the name of b's child
- **THEN** the buffer is unchanged, Neovim receives no request, and the promise settles with `landed: true`

#### Scenario: Names from older versions

- **WHEN** a plugin holds names without a uuid for two blocks, the person types a new block above both in Neovim, and the plugin moves one before the other
- **THEN** the server follows both names, and the block moves before the other

#### Scenario: A target changed since its name

- **WHEN** a plugin holds a target's name without a uuid, the person then types in the target's first line, and the plugin calls `host.moveBlock` with it
- **THEN** the promise settles with `landed: false` and reason `stale`, and Neovim receives no request

#### Scenario: A block on another page

- **WHEN** a plugin calls `host.moveBlock` with the uuid of a block on another page
- **THEN** nothing moves, the browser's console shows a warning that names the plugin, and the promise settles with `landed: false` and reason `refused`
