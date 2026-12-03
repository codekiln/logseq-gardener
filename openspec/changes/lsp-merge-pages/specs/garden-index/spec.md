## ADDED Requirements

### Requirement: A rename to the title of another page merges the two pages

When the new name, trimmed, is the title of one other page in any letter case, and neither page is a journal, `GardenIndex::rename_page` SHALL return a plan that merges the renamed page into that page, as Logseq's `merge-pages!` does. The plan SHALL replace every name that names the renamed page by its title with the other page's title as that page writes it. It SHALL add one replacement at the end of the other page's file that holds the renamed page's leading properties other than `title::` as the properties of one block, followed by the renamed page's blocks with their names replaced. That replacement SHALL start with a line break when the other page's last line has none, SHALL leave an empty line after an other page that holds only properties, and SHALL end with a line break only when the other page's text ends with one. The plan SHALL mark the renamed page's file for deletion, with no replacement and no rename, and SHALL list the merge in `RenamePlan::merges`. A renamed page with no text to add SHALL add no replacement to the other page.

Namespace children of the renamed page SHALL keep their titles, file names and the names that lead to them. A page whose title holds `[[old]]` SHALL follow the rename. `:default-home {:page "…"}` in `logseq/config.edn` SHALL get the other page's title when it names the renamed page.

A name that no file answers to SHALL be renamed to the title of a page by its references alone, with no file deleted.

#### Scenario: A page with properties, a link to itself and a namespace child

- **WHEN** page `Fruit`, whose file holds `title:: Fruit`, `alias:: Produce`, `tags:: [[Food]], fruit` and a block `- Grows on trees. See [[Fruit]].` with the nested block `- [[Fruit/Apple]]`, is renamed to `crop` in a garden where `pages/Crop.md` holds `- A crop is grown, like [[fruit]].`
- **THEN** `pages/Crop.md` holds `- A crop is grown, like [[Crop]].`, then `- alias:: Produce` with `tags:: [[Food]], Crop` as its second line, then `- Grows on trees. See [[Crop]].` with `- [[Fruit/Apple]]` nested, the plan deletes `pages/Fruit.md`, and the page `Fruit/Apple` keeps its name

#### Scenario: The end of the page that gets the blocks

- **WHEN** a page that holds `- a` is merged into pages whose text is `- b` with a line break, `- b` without one, and `alias:: En` with a line break
- **THEN** the pages hold `- b`, `- a` and a line break; `- b` and `- a` without a line break at the end; and `alias:: En`, an empty line, `- a` and a line break

#### Scenario: A name with no file

- **WHEN** the name `ghost`, which a page writes as `[[ghost]]`, `#Ghost` and `[[ghost/child]]`, is renamed to `spirit` in a garden with the page `Spirit`
- **THEN** the names become `[[Spirit]]`, `#Spirit` and `[[ghost/child]]`, and the plan deletes no file

#### Scenario: A journal

- **WHEN** a journal is renamed to the title of a page
- **THEN** the answer is a refusal that names the page's file

## MODIFIED Requirements

### Requirement: Refused renames

`GardenIndex::rename_page` SHALL return a `RenameRefusal` whose text states the reason, and no plan, when the new name is empty after trimming or holds a line break; when the new title of the page belongs to another page by an alias, or to several pages; when the new title of a namespace child or of a page whose title holds a link belongs to another page by title or alias; when a new title spells a journal date; when a name that only references carry would become an alias of a page; when several files answer to the old name; when the old name is a journal date with no file; when the title of a page that gets a new title, or of a page a merge deletes, is written outside a `title::` line; when a new title gives an empty file name; and when a file exists at a new path. A new name equal to the page's title SHALL give an empty plan. A new name that only references carry, or that is one of the page's own aliases, SHALL be accepted.

#### Scenario: The new name belongs to another page by an alias

- **WHEN** page `A` is renamed to `bee` in a garden where `pages/B.md` declares `alias:: Bee`
- **THEN** the answer is a refusal that names `pages/B.md`

#### Scenario: An empty name

- **WHEN** a page is renamed to a name of spaces, or to `/`
- **THEN** the answer is a refusal

#### Scenario: A name only references carry

- **WHEN** page `A` is renamed to `Ghost`, which a link names and no file answers to
- **THEN** the answer is a plan
