## Context

Logseq Desktop 0.10.15 registers two flashcard commands in its `/` menu, `Cards` and `Cloze`, from its flashcard extension ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L770-L777)). They join the menu after the built-in commands, through `*extend-slash-commands` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L307)), so they come after `Code block`. Each writes its macro with `:backward-pos 2`, which leaves the cursor before the closing braces. Logseq renders a `{{cards}}` block as a small review, and a click on it opens the full review of that block's query ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L697-L700)). The query is the macro's arguments joined.

`lsg` already lists Logseq's built-in `/` commands in Logseq's order in the SDK, and the server offers them as completion. The plugin's `<localleader>f`, and `:Lsg cards` with no deck, ask `lsg.cardDecks` for the deck list and open a picker.

## Goals / Non-Goals

**Goals:**

- Offer `/Cards` and `/Cloze` as Logseq does, in Logseq's order.
- Review the deck under the cursor from the key that already reviews flashcards.

**Non-Goals:**

- Logseq's "Make a Flashcard" block menu item, which adds `#card` to selected blocks. Typing `#card` already makes a card, and this item belongs with a block context menu, which `lsg` does not have yet.

## Decisions

### Add the two commands to the SDK's list after `Code block`

The SDK's list of `/` commands is in Logseq's order, and Logseq appends extension commands after `Code block`. A new group of two text commands after the advanced group keeps that order and reuses the snippet path that `Query` uses. The alternative, registering them from the plugin, would leave other editors without them and split one menu across two places.

### Find the deck under the cursor in the server

The plugin could match `{{cards …}}` on the cursor's line in Lua. The server already parses macros and knows a block's extent, so it finds the macro in a block that spans several lines, and it writes the query exactly as the deck list writes it, so the deck it names always matches a deck the server reviews. The plugin sends the position with the request it already makes, and the answer gains one field, `here`. One request serves both outcomes: the review of `here`, or the picker from the same answer.

The server looks only at the deepest block that holds the cursor, from that block's own lines, not its children, so a cursor on a parent block opens the picker: in Logseq, only the `{{cards}}` block itself opens its deck.

### Keep one key

`<localleader>f` reviews the deck under the cursor and otherwise opens the picker. A second key would ask a learner to remember which of two keys does what, while one key does the expected thing in each place. `:Lsg cards` follows the same rule, since the key runs that command.

## Risks / Trade-offs

- [A person on a `{{cards}}` block who wants a different deck] → `:Lsg cards` with a deck, or `<localleader>f` from any other line, opens the picker.
- [A newer plugin with an older server] → the older server ignores the position and answers no `here`, so the plugin opens the picker as before.
