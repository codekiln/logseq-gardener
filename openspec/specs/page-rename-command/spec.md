## Purpose

`lsg rename` renames a page in a Logseq garden from the command line, and updates every link, tag, embed and property value that names the page, as a rename in Logseq does. Agents and scripts use it to rename many pages, such as a whole namespace, without opening an editor.

## Requirements

### Requirement: Rename a page from the command line

`lsg rename OLD NEW` SHALL read the garden at `--graph DIR`, or the nearest folder at or above the working directory that contains `logseq/config.edn`, plan the rename of the page that `OLD` names with `GardenIndex::rename_page`, and apply the plan to the files on disk: the same text edits, file renames, merges and refusals as `textDocument/rename` in `lsg lsp`. It SHALL print each file it changes or renames, one per line, or a JSON report with `--format json`. A refused rename SHALL exit 1 with the refusal's message on stderr and change no file. A name that matches no page SHALL exit 1 and change no file. The rename SHALL also rewrite each `:lsg/redirects` target in `logseq/config.edn` that names the renamed page or a page under its namespace, so every old name keeps pointing straight at the page's newest name. The rename SHALL also change each `:favorites` entry that names one of those pages to the page's new name, in the new name's letter case, and keep the entry where it was in the list. Logseq 0.10.15's [`rename-page-aux`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L507-L510) updates `:favorites` too, but moves the new name to the front of the list in lower case.

#### Scenario: Rename a page and its links

- **WHEN** a contributor runs `lsg rename Fruit "Sweet Produce"` in a copy of `tests/fixtures/lsp-rename-garden/before`
- **THEN** every file of the copy equals the file of the same name in `tests/fixtures/lsp-rename-garden/after`, and the output lists each changed file

#### Scenario: Rename a namespace parent with no file

- **WHEN** a garden has `pages/lsg___How To___Install with mise.md` and no `pages/lsg___How To.md`, and a contributor runs `lsg rename "lsg/How To" lsg/How-To`
- **THEN** the file is `pages/lsg___How-To___Install with mise.md` and every link to the page names `lsg/How-To/Install with mise`

#### Scenario: A second rename keeps redirects direct

- **WHEN** `logseq/config.edn` sets `:lsg/redirects {"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}` and a contributor runs `lsg rename lsg/How-To/Install-with-mise lsg/Guide/Install-with-mise`
- **THEN** the entry's target is `lsg/Guide/Install-with-mise`, and the page file and its links use the new name

#### Scenario: Favorites follow the rename

- **WHEN** `logseq/config.edn` sets `:favorites ["Home" "lsg/How To/Install with mise"]` and a contributor runs `lsg rename "lsg/How To" lsg/How-To`
- **THEN** `:favorites` is `["Home" "lsg/How-To/Install with mise"]`

#### Scenario: A refused rename

- **WHEN** a contributor renames a page to a name that another page declares as an alias
- **THEN** the command exits 1, stderr names that page, and no file changes

### Requirement: Preview a rename

`lsg rename --dry-run OLD NEW` SHALL print the files the rename would change or rename and SHALL write nothing.

#### Scenario: Dry run

- **WHEN** a contributor runs `lsg rename --dry-run Fruit "Sweet Produce"` in a copy of the fixture garden
- **THEN** the output lists the files a rename would change, and every file is unchanged
