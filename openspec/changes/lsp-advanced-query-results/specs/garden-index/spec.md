## ADDED Requirements

### Requirement: Evaluate the query block at an offset

The index SHALL find the `#+BEGIN_QUERY` block that holds an offset, from the start of the line that holds `#+BEGIN_QUERY` to the end of `#+END_QUERY`, in any letter case, where the line holds only a bullet or indentation before `#+BEGIN_QUERY`. It SHALL read the map between the two lines. A simple `:query` SHALL be evaluated as a `{{query …}}` is, keeping blocks whose parent block matches when the map sets `:remove-block-children? false`. A Datalog `:query` SHALL run over every titled document, with its `:result-transform` and without its `:view`, and answer with the start of each page's file.

#### Scenario: A simple query in a map

- **WHEN** the index evaluates `{:query [[Fruit/Pear]]}` in a query block of the fixture garden
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: Children kept

- **WHEN** the map also sets `:remove-block-children? false`
- **THEN** the answer also holds `also called [[Pyrus]]` in `pages/Fruit.md`

#### Scenario: A Datalog query over pages

- **WHEN** the map's `:query` matches pages whose `type` property holds `Category`, and the map has a `:view`
- **THEN** the answer is the start of `pages/Fruit.md` and of `pages/Recipes.md`

#### Scenario: A block without its end line

- **WHEN** the document has `#+BEGIN_QUERY` and no `#+END_QUERY`
- **THEN** the index finds no query block
