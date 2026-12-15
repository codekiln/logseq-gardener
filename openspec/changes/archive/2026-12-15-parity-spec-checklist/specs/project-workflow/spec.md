## ADDED Requirements

### Requirement: Check a requirement that names pages against Logseq's app

`.rulesync/rules/logseq-parity.md` SHALL say that parity follows what the Logseq 0.10.15 app shows when Logseq's export and app disagree, SHALL link Logseq/Concept/Logical-Page for when a page exists, SHALL list the page cases a requirement that names pages must cover or explain, and SHALL say to search every capability for a missing case before closing its bug. `openspec/config.yaml` SHALL give the spec artifact rules that point to that file.

#### Scenario: Writing a spec
- **WHEN** an agent runs `openspec instructions specs --change <name>`
- **THEN** the instructions' rules name `.rulesync/rules/logseq-parity.md`

#### Scenario: Generated agent rules
- **WHEN** a contributor runs `rulesync generate`
- **THEN** each tool's generated rules include the Logseq parity rule
