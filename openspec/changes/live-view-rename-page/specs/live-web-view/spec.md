## ADDED Requirements

### Requirement: Rename a page by editing its title

In the live view, a click on the page's title SHALL replace the title with an input that holds the title and has the focus, as Logseq 0.10.15's `page-title` does ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L312-L356)). The click SHALL do nothing when it holds Shift, when the page is a journal, while the view is zoomed in, and on a page that no Neovim buffer holds.

`Enter`, or the input losing the focus, SHALL act on the name as Logseq's `blur-fn` does ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L242-L311)), after trimming it and taking off double quotes around it:

- The same name SHALL close the input and change nothing.
- An empty name SHALL show the warning `Illegal page name!` and put the old name back in the input, which keeps the focus.
- Otherwise the browser SHALL ask `lsg lsp` with `POST /_lsg/live/rename`, naming the page's file and the new name, what the name would do. `lsg lsp` SHALL plan the rename as `textDocument/rename` plans it, and SHALL answer `same` for an empty plan, `merge` when the plan merges the page into another or when the new name differs from the title in more than letter case and a link, tag or property value names it, `rename` for any other plan, and the refusal's message when the plan is refused.
- For `merge` the browser SHALL ask `Page “<name>” already exists, merge to it?`, and for `rename` `Do you really want to change the page name to “<name>”?`, with Delete page's dialog: Cancel and Yes, the focus on Yes. Cancel, `Escape` or a click outside SHALL put the old name back in the input, which keeps the focus.
- A refusal SHALL show its message as a warning and put the old name back in the input, which keeps the focus.

`Escape` in the input SHALL put the old name back and close the input.

Yes SHALL send the name with `POST /_lsg/live/rename` and `run: true`. `lsg lsp` SHALL plan the rename again, send its workspace edit to the editor session that holds the page's buffer as one `workspace/applyEdit`, and answer the browser once the editor answers. When the editor applied the edit, the answer SHALL name the address of the renamed page, or of the page it merged into, and the browser SHALL go to that address. When the editor refuses the edit, does not answer in time, or no longer holds the page, the view SHALL say so and the input SHALL close with the old name. When the editor applied the edit and the view can't name the new page's address, the view SHALL say that Neovim renamed the page and ask the person to open it again from Neovim. After a merge, the editor SHALL show the page the renamed page merged into once the renamed page's file is gone, as after `textDocument/rename`.

The page cases of Logseq parity:

- A page with a file: the title renames it, as the scenarios show.
- A page that only a link, a tag or a property value names, and a namespace parent with no file: no buffer holds the page, so the title does nothing, as for any page the view shows with no file.
- An alias: a new name that is another page's alias is refused, as `textDocument/rename` refuses it, and links written with the renamed page's own aliases stay.
- A journal with a file, and a journal with no file: the title does nothing, as Logseq's does for a journal.
- A name in another letter case: renames the page, and does not merge.
- A page hidden by `public:: false` or by `:hidden` in `logseq/config.edn`: renames as any page with a file does, since Logseq renames it too.
- The pages Logseq makes for property keys and in every graph: with a file, such as `contents.md`, the title renames it, as Logseq's title does; with no file, the title does nothing.

#### Scenario: Rename a page

- **WHEN** the view shows `Pear`, which `Fruit` links to as `[[Pear]]`, and the person clicks the title, types `Pears`, presses `Enter` and answers Yes
- **THEN** the editor gets one `workspace/applyEdit` that renames `pages/Pear.md` to `pages/Pears.md` and changes the link to `[[Pears]]`, and once the editor has applied it, the browser shows the page at `Pears`'s address

#### Scenario: Merge into another page

- **WHEN** the view shows `Pear`, the garden has `Apple`, and the person renames `Pear` to `apple`
- **THEN** the browser asks `Page “apple” already exists, merge to it?`, and Yes goes to `Apple`'s address once the editor has applied the merge

#### Scenario: Change the letter case

- **WHEN** the person renames `Pear` to `pear`
- **THEN** the browser asks `Do you really want to change the page name to “pear”?`

#### Scenario: The same name

- **WHEN** the person clicks the title of `Pear` and presses `Enter` without typing
- **THEN** the input closes and no request goes to the editor

#### Scenario: An empty name

- **WHEN** the person clears the input and presses `Enter`
- **THEN** the view warns `Illegal page name!`, the input holds `Pear` again, and no request goes to the editor

#### Scenario: Cancel

- **WHEN** the person renames `Pear` to `Pears` and answers Cancel, or presses `Escape` in the dialog
- **THEN** the input holds `Pear` with the focus, and no request goes to the editor

#### Scenario: Escape

- **WHEN** the person types `Pears` in the input and presses `Escape`
- **THEN** the title shows `Pear` and no request goes to the editor

#### Scenario: A refused name

- **WHEN** another page has the alias `Pome` and the person renames `Pear` to `Pome`
- **THEN** the view warns with `lsg lsp`'s reason, the input holds `Pear`, and no request goes to the editor

#### Scenario: A journal

- **WHEN** the view shows a journal and the person clicks its title
- **THEN** no input opens

#### Scenario: A namespace parent

- **WHEN** the garden has `Fruit` and `Fruit/Pear`, and the person renames `Fruit` to `Produce`
- **THEN** the edit also renames `Fruit/Pear` to `Produce/Pear`, as `textDocument/rename` does
