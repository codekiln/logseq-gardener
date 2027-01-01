## ADDED Requirements

### Requirement: Renderer slots follow the open page

In the live web view, after a change from the editor, the host SHALL call each `onMacroRendererSlotted` listener once for each slot whose nearest block with a line is a block the change reports as `changed` or `added`, with a signal that aborts when that block's change-event signal aborts, before it calls `onPageChanged` listeners. When the change replaced all of `<main>`, the host SHALL call the listener once for every slot in `<main>`, and a slot outside every block SHALL get a signal that aborts at the next such replacement. When the host calls a version 1 plugin's `onPageAdopted` listeners again after a change, it SHALL NOT call that plugin's slot listeners a second time for the same slot. A slot filled when the listener registered SHALL get a signal that aborts when its block changes again or is removed, or when the plugin's page signal aborts. A click or a Shift-click inside a slot SHALL neither open the block editor nor select the block, as Logseq 0.10.15 stops a slot's `mousedown` from reaching its block ([`plugins.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/plugins.cljs#L975-L1000)).

#### Scenario: The slot's block changes

- **WHEN** a plugin drew into the slot of `- {{renderer :kanban, todo}}` and the person changes that block to `- {{renderer :kanban, done}}` in Neovim
- **THEN** the listener runs once with the new slot and `arguments` `[":kanban", "done"]`, and the signal of the first call is aborted

#### Scenario: Another block changes

- **WHEN** a plugin holds a slot's signal and the person changes a different block that holds no slot
- **THEN** the listener does not run and the held signal stays unaborted

#### Scenario: The slot's block is removed

- **WHEN** the person deletes the block that holds a slot
- **THEN** the signal of the slot's last call is aborted

#### Scenario: A version 1 plugin is active

- **WHEN** a plugin that only listens for adoption is active, so each change replaces `<main>`, and the person changes a block
- **THEN** each slot listener runs exactly once for each slot in the new `<main>`

#### Scenario: A click inside a plugin's view

- **WHEN** a plugin drew a clickable element, such as a list item with a click handler, into a slot and the person clicks it
- **THEN** the element's own handler runs and the block editor stays closed
