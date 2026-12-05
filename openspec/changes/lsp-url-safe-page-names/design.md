## Context

codekiln wants each page's name, file name and published URL to be the same string, apart from `/` becoming `___` on disk, as [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md) describes. A space breaks this, because a URL writes it as `%20`, and so does any character that Logseq 0.10.9's `tri-lb-file-name-sanity` writes as a `%` escape in a file name. `lsg` already computes Logseq's file name for a page in `page_file_name` in `file_names.rs`, and `lsg lsp` already renames a page with `textDocument/rename`: it moves the file, rewrites every link, tag, embed and property value, merges into a page that already has the new title, and refuses a name that is another page's alias.

Most page files in codekiln's encode garden have a space or a `%` in the name, and many of them are question pages whose titles end with `?`, such as `1Password/Q/Can I …?`. codekiln's Neovim configuration starts `lsg lsp` with the folder that holds `logseq/config.edn` as its root, so a garden in a folder of a repository, such as `logseq-gardener-docs/`, is the server's root like any other garden.

## Goals / Non-Goals

**Goals:**

- A garden that follows the rule shows a warning on the open page whose name breaks it, and `<leader>ca` renames the page with every link following, with no configuration beyond one key in `logseq/config.edn`.
- In a garden without the key, `lsg lsp` behaves as before.

**Non-Goals:**

- Warning about an alias, or about a symbol a phone keyboard lacks such as `♯`, which Logseq keeps in the file name. [My/Principle/Referential-Transparency](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Referential-Transparency.md) forbids both, and a later change can add those warnings once the page names themselves are fixed.
- Renaming every page in one command. This change fixes the page in front of the person, who reviews each new name.

## Decisions

### Turn the check on with `:lsg/url-safe-page-names true`

A person turns the check on for one garden by adding `:lsg/url-safe-page-names true` to that garden's `logseq/config.edn`, beside `:lsg/plugins` and `:lsg/offline`. Without that line the check is off, because Logseq accepts spaces in page names and most gardens have them. Every editor that runs `lsg lsp` on the garden reads the same file, so each one gives the same warnings. The key's name states the garden's rule: its page names are URL-safe. codekiln opens several gardens and wants URL-safe names in only some of them, so a setting in the editor's configuration would turn the check on in the wrong gardens.

The key is read with the other settings in `GardenSettings`, so a change to `config.edn` reloads it as it reloads every setting, and the server publishes the open documents' diagnostics again.

### What counts as unsafe

A page name is unsafe when it holds white space, or when Logseq would write a `%` escape in its file name. The check finds an escape by counting `%` in `page_file_name(name, TripleLowbar)` and in the name: a file name with more `%` than the name holds an escape. The check always uses the `:triple-lowbar` format, whatever the garden's `:file/name-format` says, because the older legacy format writes every `/` as an escape and no new name could pass. Journals are skipped, because their names come from dates, such as `Dec 5th, 2026`.

### Put the warning on the title, for open documents only

The warning goes on the `title::` value when the page has one, since that is the name, and on the first line otherwise; `<leader>ca` on that line finds it. The server publishes it only for documents the client has open. A garden-wide rename rewrites many files on disk, and the server publishes problems of files that change outside the editor; a page name warning on each of them would bury the warnings the person is acting on.

### Suggest a name mechanically, or not at all

The suggestion works on each segment between `/`: `#` after a note letter `A` to `G` at the end of a word becomes `-sharp`, as `Music/Note/4/G-sharp` in the principle shows; `?` and `"` are dropped; `:` before a space is dropped, as in `Ref: Foo`; words split at white space are joined with `-`, so `A / B` gives `A/B` and `A - B` gives `A-B`. Any other escaped character, such as `*`, `|` or `:` inside `12:30`, has no obvious spelling, and the suggestion is checked again: when it is still unsafe, the server offers no action, and the person names the page with `<leader>cr`.

### Rename the page with the code behind `<leader>cr`

The quick fix runs the same code as `textDocument/rename`, the request behind `<leader>cr`. `rename::plan_page` works out the new file name and every link to rewrite, reading an unsaved `logseq/config.edn` buffer as a rename does, and `rename::workspace_edit` turns that into the edit the editor applies. So the quick fix refuses, merges and moves files the way a rename does. The action's title says `Merge page into <name>` when the rename merges the page into another, since the page's file goes away. The server works out the rename only for a warning the request's range touches, so a code action request elsewhere on the page takes no longer than before.

When the rename is refused, such as for a name that is another page's alias, a client that supports `disabled` gets the action with the rename's error as its reason, so the person learns why. Neovim 0.12 lists `codeAction.disabledSupport`, marks such an action `(disabled)` in the menu, and shows its reason when it is chosen. Other clients get no action, as the protocol asks.

## What Neovim showed

In headless Neovim 0.12.6 with codekiln's LazyVim configuration and a release build of this branch, on 2026-12-05:

- In a scratch garden that sets `:lsg/url-safe-page-names true`, `pages/Pear tart.md` showed `The page name Pear tart is not URL-safe: it has a space` on its first line. The code action menu on that line offered `Rename page to Pear-tart`; applying it renamed the file to `pages/Pear-tart.md` and changed `[[Pear tart]]` in `pages/Recipes.md` to `[[Pear-tart]]`.
- `pages/Music___Note___4___G%23.md` showed the warning on `Music/Note/4/G#` after `title:: `, with the cursor at the start of the line the menu offered `Rename page to Music/Note/4/G-sharp`, and applying it gave `pages/Music___Note___4___G-sharp.md` with `title:: Music/Note/4/G-sharp`.

On a copy of the encode garden with the key turned on, 20 code action requests on the first line of `My/Principle/Favor Readers Over Writers`, which eight files link, took 9.7 ms at the median and 15.1 ms at most, and each offered `Rename page to My/Principle/Favor-Readers-Over-Writers`. A request on a line without the warning took 0.2 ms.

## Risks / Trade-offs

- [A suggestion may read oddly, such as a long question title turned into a long hyphenated name] → The person sees the name in the action's title before applying it, and can rename by hand instead.
- [Planning a rename on a large garden takes time on each request on the warning's line] → The plan is computed only when the request touches the warning, as `textDocument/rename` does.

## Resolved Questions

### 1 - Where does the setting live?

In `logseq/config.edn`, under `:lsg/url-safe-page-names`, so the garden carries its rule.

### 2 - What happens when the suggestion is another page's title or alias?

The quick fix does what a rename does. When the suggestion is another page's title, it merges the two pages and the action reads `Merge page into <name>`. When the suggestion is another page's alias, the server refuses the rename and sends the action disabled with the reason, or leaves it out for a client that cannot show a disabled action.

## Open Questions

None.
