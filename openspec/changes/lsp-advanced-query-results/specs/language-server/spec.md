## ADDED Requirements

### Requirement: Find references on a query block

`textDocument/references` at a position inside a `#+BEGIN_QUERY` block SHALL answer with the locations of the index's matches for the block, in the negotiated position encoding, in place of page references. For a map that does not read, or a Datalog query the index cannot run, the server SHALL answer with an error and send a `window/showMessage` warning that holds the reason.

#### Scenario: On the bullet of a query block

- **WHEN** a client asks for references on the bullet of a block whose map is `{:title "Pears" :query [[Fruit/Pear]]}`
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: A Datalog query over blocks

- **WHEN** a client asks for references on a block whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]`
- **THEN** the server answers with an error whose message names `(:block/marker)`

#### Scenario: A map that does not read

- **WHEN** a client asks for references on a block whose map is `{:query (and [[Fruit/Pear]]}`
- **THEN** the server answers with an error whose message starts with `lsg lsp could not run the query`
