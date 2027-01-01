## ADDED Requirements

### Requirement: A block's properties from a plugin

In the live web view, the host SHALL provide `host.getBlockProperty(block, key)`, `host.upsertBlockProperty(block, key, value)` and `host.removeBlockProperty(block, key)`, as Logseq 0.10.15's plugin API does ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L784-L792)), each returning a promise. `block` SHALL be a block name, or a block's `uuid` as a string. Each call SHALL read the block's text as `host.text` does, and a call that changes the block SHALL write the new text as `host.edit` does, with the name `host.text` returned, so that it settles `landed`, `stale`, `refused` or `timeout` as `host.edit` does and never overwrites a change made after the read. The key SHALL match a property line's key regardless of letter case, and SHALL be written in lower case.

A block's properties SHALL be the lines of the form `key:: value` that follow its first line, or that start at its first line when that line is itself a property, as Logseq's `simplified-property?` reads them ([`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L47-L51)).

- `getBlockProperty` SHALL settle with the property's value as the buffer holds it, trimmed, or with `null` when the block has no such property or cannot be read.
- `upsertBlockProperty` SHALL write `key:: value`, with `value` converted to text and trimmed. When the block has the property, its line SHALL take the new value in place. Otherwise the line SHALL go after the block's last property, or on the line after its first line when it has none, and before a `collapsed::` line, as Logseq's `set-block-property!` and its file writer order them ([`editor/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor/property.cljs#L73-L140), [`file/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L20-L30)). An `id::` line SHALL NOT be kept last. A `value` that holds a line break SHALL settle with `landed: false` and reason `refused`, and nothing SHALL be sent.
- `removeBlockProperty` SHALL remove the property's line. When the block has no such property, it SHALL settle with `{ landed: true, block }` and send nothing.

Each change SHALL settle with `{ landed: true, block }` as `host.edit` does, and SHALL leave the buffer unsaved. The block's first line, its other properties and its other lines SHALL keep their text.

#### Scenario: Set a new property

- **WHEN** a plugin calls `host.upsertBlockProperty` with the name of the block `Water the plants`, whose only property is `id:: 6512a0f4-0000-4000-8000-000000000003`, the key `status` and the value `done`
- **THEN** the Neovim buffer holds the block with `id::` and then `status:: done` under its first line, unsaved, and the promise settles with `landed: true`

#### Scenario: Set a property on a block without properties

- **WHEN** a plugin sets `status` to `done` on a block whose text is two lines and has no properties
- **THEN** `status:: done` is the block's second line, and the old second line follows it

#### Scenario: Keep collapsed last

- **WHEN** a plugin sets a new property on a block with `collapsed:: true`
- **THEN** the new property's line sits right before `collapsed:: true`

#### Scenario: Change a property in place

- **WHEN** a plugin sets `status` to `done` on a block whose properties are `Status:: todo` and then `owner:: Ann`
- **THEN** the block's properties are `status:: done` and then `owner:: Ann`

#### Scenario: Read a property

- **WHEN** a plugin calls `host.getBlockProperty` with the key `status` on a block with `status:: done`, and with the key `owner` on the same block
- **THEN** the first promise settles with `done` and the second with `null`

#### Scenario: Remove a property

- **WHEN** a plugin calls `host.removeBlockProperty` with the key `status` on a block with `status:: done` and `owner:: Ann`
- **THEN** the buffer holds the block with `owner:: Ann` and without the `status::` line, and the promise settles with `landed: true`

#### Scenario: Someone typed first

- **WHEN** the person types in the page after the host read the block and before the property's edit reaches Neovim
- **THEN** the promise settles with `landed: false` and reason `stale`, and the person's typing stays

#### Scenario: A value with a line break

- **WHEN** a plugin sets a property to a value that holds a line break
- **THEN** the promise settles with `landed: false` and reason `refused`, and Neovim receives no request
