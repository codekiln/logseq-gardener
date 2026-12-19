## MODIFIED Requirements

### Requirement: Property candidates

For a property key, the index SHALL offer the keys written in the garden and SHALL leave out Logseq's card scheduling properties and the keys in `:block-hidden-properties`. It SHALL rank keys in groups: a key equal to the typed text, then a key that starts with the typed text, then the other keys. It SHALL order each group with Logseq's fuzzy page score, comparing without regard to letter case, then by how many lines write the key, and SHALL leave out a key that scores zero. A key candidate SHALL insert the key, `::` and a space.

For a property value, the index SHALL offer the values already written for that key, as Logseq 0.10.15's menu after `key::` does, and SHALL rank them the way it ranks keys. That menu, [`property-value-search`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L269-L294), lists only what [`get-property-values`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1407-L1443) returns for the key, and it treats `tags` and `alias` like any other key. A check of the app on 2026-12-19 showed the same.

For `tags`, `alias`, `aliases` and a key in `comma_separated_properties`, whose values Logseq reads as page names separated by commas, the index SHALL complete the name after the last comma. It SHALL offer a written value that names one page or none as its whole text, and a value that names several pages as one candidate for each name: `[[name]]` when the value writes `[[name]]`, `#name` when it writes `#name`, and the bare name otherwise, as `get-property-values` does. When values write the same name in different letter case, such as `Fruit` and `fruit`, the index SHALL offer each one as written, as `get-property-values` lists each distinct value.

The index offers a name after a key only when a value of that key writes it, whatever kind of page the name belongs to. A journal's title, a namespace name such as `Fruit/Apple`, an alias and a page marked `public:: false` are offered when a value writes them. The namespace parent `Fruit`, which has no file, and a journal with no file are offered only when a value writes them too. The index reads no file under a folder listed in `:hidden`, so it offers no value written there.

#### Scenario: Keys without hidden ones

- **WHEN** a garden writes `type::`, `card-last-score::` and a key listed in `:block-hidden-properties`
- **THEN** the key candidates include `type` and leave out the other two

#### Scenario: Values of a key

- **WHEN** the typed text after `type::` is `rec` and a block writes `type:: recipe`
- **THEN** the candidates include `recipe`

#### Scenario: The tags already written

- **WHEN** blocks write `tags:: alpha, [[beta gamma]]` and `tags:: delta`, and the typed text after `tags::` is blank
- **THEN** the candidates are `[[beta gamma]]`, `alpha` and `delta`

#### Scenario: Pages that are not tags stay out of the menu after `tags::`

- **WHEN** the garden has a page file `Zeta`, a link-only page `Zebra`, a tag-only page `Zulu`, a property key page `color`, the built-in page `TODO` and `color:: red`, and no `tags::` value names any of them
- **THEN** the candidates after `tags:: z`, `tags:: col`, `tags:: tod` and `tags:: red` hold none of those names

#### Scenario: The aliases already written

- **WHEN** a page writes `alias:: Uno Alias` and the typed text after `alias::` is `uno`
- **THEN** the candidates are `Uno Alias`

#### Scenario: A name after a comma

- **WHEN** a block writes `tags:: fruit` and the typed text is `tags:: sweet, Fru`
- **THEN** the candidates are `fruit`, and the replaced range is `Fru`

#### Scenario: Every page after `#` or `[[` in a value

- **WHEN** the garden has a page file `Zeta` that no `tags::` value writes, and the typed text is `tags:: [[Ze` or `tags:: #Ze`
- **THEN** the candidates are page name candidates and include `Zeta`
