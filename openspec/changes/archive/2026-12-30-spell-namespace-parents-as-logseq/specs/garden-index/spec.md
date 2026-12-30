## ADDED Requirements

### Requirement: Spell a title's namespace parent as Logseq keeps it

For a page link, a tag or a page-valued property value, the index SHALL offer each namespace parent of a page title that no file answers to in the spelling Logseq 0.10.15 keeps. Logseq's file parser makes a page for each namespace parent of a file's title ([`extract-pages-and-blocks`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L194-L200)) and of each name the file's blocks write, and keeps the spelling of a page that already exists ([`page-name->map`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L297-L306)). So the spelling SHALL be that of the first file in Logseq's read order, as the `markdown-page-titles` requirements define it, that refers to the parent. A file SHALL refer to the parent when its title sits under the parent, or when it writes the parent or a longer name under it as a link, a tag or a page-valued property value. In that file, Logseq saves the blocks' pages after the title's, so a name a block writes SHALL give the spelling ahead of the title, chosen among the file's blocks as the requirement "Offer pages that only references create" gives it. When an open buffer changes that spelling, completion SHALL offer the buffer's.

The other page cases follow from this rule or do not apply. A parent with a file keeps its file's title. An alias with a slash makes no namespace parent here, and an alias's own spelling is [Issue #1675](https://github.com/codekiln/logseq-gardener/issues/1675). A journal title has no namespace parent. A page hidden by `public:: false` still has a title whose parents Logseq makes, and a file under `:hidden` is not read, so it refers to no parent. The pages Logseq makes for property keys and in every graph have no namespace parents.

#### Scenario: A journal Logseq reads first spells the parent

- **WHEN** `journals/2026_01_02.md` writes `[[Rulesync/Skill/B]]` and `pages/rulesync___Skill___A.md` exists, and a person types `[[rulesync/skill`
- **THEN** completion offers `Rulesync/Skill`, not `rulesync/Skill`

#### Scenario: A block wins over its file's title

- **WHEN** `pages/Foo___Bar.md` writes `[[foo/Baz]]` and no other file refers to `foo`
- **THEN** completion offers `foo`

#### Scenario: An earlier link wins over a later title

- **WHEN** `pages/aaa.md` writes `[[Zed/x]]` and `pages/zed___Y.md` exists
- **THEN** completion offers `Zed`

#### Scenario: An earlier title wins over a later link

- **WHEN** `pages/abc___One.md` exists and `pages/bbb.md` writes `[[ABC/Two]]`
- **THEN** completion offers `abc`

#### Scenario: Between two titles, the file Logseq reads first wins

- **WHEN** `pages/Mmm___One.md` and `pages/mmm___Two.md` exist
- **THEN** completion offers `Mmm`

#### Scenario: A tag and a property value refer to the parent

- **WHEN** `pages/ccc.md` writes `#[[Tagged/x]]`, `pages/ddd.md` writes `tags:: [[Valued/x]]`, and `pages/tagged___Y.md` and `pages/valued___Y.md` exist
- **THEN** completion offers `Tagged` and `Valued`

#### Scenario: A parent with a file keeps its title

- **WHEN** `pages/kit.md` and `pages/Kit___Part.md` exist
- **THEN** completion offers `kit`

#### Scenario: An open buffer respells the parent

- **WHEN** in the garden of the first scenario the journal is open in a buffer that writes `[[rulesync/skill/B]]`
- **THEN** completion offers `rulesync/skill`, and after the buffer writes no link under the parent, `rulesync/Skill`
