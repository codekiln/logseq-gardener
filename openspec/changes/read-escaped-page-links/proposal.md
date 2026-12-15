## Why

The language server dropped every page link whose name holds an escape, such as `[[¯\_(ツ)_/¯]]` in the encode garden. The parser reads the name as `¯_(ツ)_/¯`, as Logseq does, and the scanner looked for that text in the source, which still holds the backslash, so it found no link. Completion, hover, definition, references and rename missed the link, and the namespace parent `¯_(ツ)_` was the last name the language server and the publisher disagreed on (#1009).

## What Changes

- When the parsed name is not in the source as written, the occurrence's name range is the text between the link's opening and closing brackets, and its target is the parsed name.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: links with escaped names are read.

## Impact

`index/occurrences.rs` and a unit test. The encode garden agreement check passes.
