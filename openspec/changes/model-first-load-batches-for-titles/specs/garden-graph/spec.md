## MODIFIED Requirements

### Requirement: Spell an alias name as the first file that refers to it does

An alias name that is no page's title is a page without a file, and SHALL take the spelling that the Logseq 0.10.15 app gives it after it first loads the garden: the spelling of the first file, in the app's spelling order, that refers to the name. That order puts the file in the earliest batch first, and within a batch the file read last, because the app saves each batch of 100 files together and a later file's page map replaces an earlier one's ([`parse-files-and-create-default-files-inner!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repo.cljs#L174-L246)). A file refers to the name when it lists it as an alias, writes a reference to it, or has a property of that name. Within that file, the last block that refers to the name SHALL give the spelling. A name that Logseq creates in every graph, such as `todo`, SHALL take Logseq's spelling, `TODO`.

#### Scenario: A block read later in the batch refers to the alias in another case
- **WHEN** `Run` has `alias:: [[Runtime]]` and `Notes`, read before it in the same batch, has the block `- Uses [[runtime]]`
- **THEN** the alias name reads `Runtime`

#### Scenario: A later file in the batch writes the alias
- **WHEN** `pages/p011.md` has `alias:: [[ali probe]]` and `pages/p012.md`, in the same batch, has the block `- [[Ali Probe]]`
- **THEN** the alias name reads `Ali Probe`

#### Scenario: Files disagree
- **WHEN** `Notes` has `- Uses [[runtime]]`, `Other` has `- Uses [[RUNTIME]]` and `Run` has `alias:: [[Runtime]]`, all in one batch
- **THEN** the alias name reads `Runtime`, the spelling of `Run`, which the app reads last

#### Scenario: A file refers to its own alias twice
- **WHEN** `Gear` has `alias:: [[Gadget]]` and two blocks `- Uses [[gadget]]` and `- Uses [[GADGET]]`
- **THEN** the alias name reads `GADGET`

#### Scenario: A property has the name
- **WHEN** `Tool` has `alias:: [[Widget]]` and `Meet`, read before it in the same batch, has the property `widget:: 1`
- **THEN** the alias name reads `Widget`

#### Scenario: Names in one alias value
- **WHEN** a page has `alias:: [[homebrew]], [[Homebrew]]` and no other file refers to the name
- **THEN** the alias name reads `Homebrew`
