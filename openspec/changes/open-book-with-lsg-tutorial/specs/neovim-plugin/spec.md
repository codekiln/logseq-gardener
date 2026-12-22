## ADDED Requirements

### Requirement: Open the book with `:Lsg tutorial`

`:Lsg tutorial [lesson]` SHALL open the LazyVim Logseq book from a copy of the plugin's documentation graph at `stdpath("data")/lsg/docs`, in any buffer, whether or not a `logseq_gardener` client is attached. It SHALL find the documentation graph in the plugin's own folder, found from the path of its Lua module, and SHALL never write to that folder. With no lesson it SHALL open the book's front page; with a lesson number such as `05` it SHALL open the lesson page whose file name holds `___05-`, and the command line SHALL complete the lesson numbers. A command modifier, such as `:vertical` or `:tab`, SHALL open the page in a new window, as `:split` with that modifier does; without one the page SHALL replace the current buffer, as `:edit` does. This requirement opens pages and decides nothing about which pages `lsg` knows, so the Logseq parity cases do not apply.

Before it opens the page, the command SHALL bring the copy up to the plugin's release. `stdpath("data")/lsg/docs-release` SHALL hold each file as the plugin last shipped it. For each file of the plugin's documentation graph that differs from the release folder:

- when the copy lacks the file, or its text equals the release folder's, the copy SHALL take the plugin's text;
- otherwise the command SHALL merge with `git merge-file --theirs`, the copy's file as ours, the release folder's as base and the plugin's as theirs; when the merge fails, the copy SHALL take the plugin's text.

A file in the release folder that the plugin no longer has SHALL leave the copy when the copy's text equals the release folder's. The release folder SHALL then hold the plugin's files.

#### Scenario: Open the book from a buffer outside a graph

- **WHEN** `:Lsg tutorial` runs in an empty buffer
- **THEN** the current buffer is the book's front page in `stdpath("data")/lsg/docs/pages/`, and a `logseq_gardener` client attaches with `stdpath("data")/lsg/docs` as its root

#### Scenario: Open a lesson beside the page

- **WHEN** `:vertical Lsg tutorial 05` runs with a page open
- **THEN** a new window on the right shows lesson 05 from the copy, and the page stays in the first window

#### Scenario: Complete the lesson numbers

- **WHEN** a user types `:Lsg tutorial ` and presses Tab
- **THEN** the completion lists `01`, `02` and the other lesson numbers

#### Scenario: The plugin's folder stays unchanged

- **WHEN** `:Lsg tutorial` opens the front page and the user folds a block with `za` and saves the page
- **THEN** the page in `stdpath("data")/lsg/docs` holds `collapsed:: true`, and the same page in the plugin's folder is unchanged

#### Scenario: An update keeps the reader's change

- **WHEN** the reader added a line to a lesson in the copy, a new release changes another line of that lesson, and `:Lsg tutorial` runs
- **THEN** the lesson in the copy holds both the reader's line and the release's change

#### Scenario: An update replaces an unchanged page

- **WHEN** the reader left a page unchanged and a new release changes it
- **THEN** after `:Lsg tutorial` the copy's page equals the new release's
