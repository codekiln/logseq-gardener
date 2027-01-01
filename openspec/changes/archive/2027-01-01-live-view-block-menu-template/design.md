**Decision:** The block menu's Make a Template item turns into Logseq's form inside the open menu. Submit sends the edit request's new `template` action with the name and the switch, and `lsg lsp` checks the name against the garden's templates before it writes `template::`, and `template-including-parent:: false` when the switch is off, on the block in one edit.

## Context

Logseq 0.10.15 draws `block-template` in the block menu, after Delete and a separator ([`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L110-L165), used at line 237); the selection menu has no such item. Clicking the item swaps it for a form inside the menu: "What's the template's name?", a field, a toggle "Including the parent block in the template?" when the block has children, on by default, and Submit. Submit trims the name, ignores a blank one, and refuses a name `template-exists?` finds, in any letter case, among every block's `template` property ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L720-L726)), with the error "Template already exists!". Otherwise it calls `set-block-property!` for `:template`, and for `:template-including-parent false` when the toggle is off, then closes the menu.

`lsg` already reads templates in `templates.rs` for `/Template` and the journal template. The live view's edit request already writes a property in `with_collapsed`, and answers with a result word the browser reports beside the block.

## Goals / Non-Goals

**Goals:**

- A Logseq user finds Make a Template where Logseq has it, sees the same form and gets the same text.
- A name that is taken is refused before anything is written.

**Non-Goals:**

- Removing a `template-including-parent:: false` line when the switch is left on. Logseq writes the property only when the toggle is off, so the live view does the same.
- Org-mode pages, as for the rest of the block menu.

## Decisions

### Check the name in `lsg lsp`, not in the browser

The browser has only the page it shows, while Logseq checks every page. `GardenIndex::has_template` reads the `template::` values of the garden's index, the same ones `/Template` offers, and compares them in lower case. Sending the garden's template names to the browser was rejected: it would add a request only this form uses, and the check could go stale between the menu opening and Submit.

### One `template` action, with a new `exists` answer

The edit request takes `action: "template"` with `template`, the name, and `including_parent`, default `true`. A taken name answers `exists`, a new word beside `stale` and `refused`, so the browser can keep the form open and show Logseq's warning there instead of beside the block. The property lines are written with a general `with_property`, which `with_collapsed` now uses too, so both follow the same rule: replace the key's line, or add it after the last property line.

### The form lives in the menu, as in Logseq

The item's entry is replaced by the form, so the menu keeps its place and `Escape` still closes it. While the focus is in the form, the menu's keys leave the field alone, the pointer no longer moves the focus between items, and `Up` and `Down` from another item return to the field. `Enter` in the field does nothing, as in Logseq, where the form turns off every shortcut and the field is in no HTML form; `Tab` reaches the switch and Submit, and the menu closes when the focus leaves it. Submit is turned off while its request is on its way, so a second click sends nothing.

Logseq shows "Template already exists!" as a notification in the corner of the window. The live view has no notifications, so the form shows the same words under the field, beside the name the person has to change. The switch is a checkbox, labeled with Logseq's question, which the browser draws without Logseq's toggle widget. Whether the block has children is read from the outline the view draws.

### Logseq parity rule

The item writes properties on a block of a page the view shows and decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The index may not hold a template typed in another buffer a moment ago.] → The index follows every open buffer's changes, as completion does, so only an edit still on its way is missed; Logseq has the same window between typing and its database.
