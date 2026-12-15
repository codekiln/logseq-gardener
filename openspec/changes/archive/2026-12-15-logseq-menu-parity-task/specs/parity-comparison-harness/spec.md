## ADDED Requirements

### Requirement: Read Logseq's `[[` menu in the desktop app

`mise run parity:menu --garden <path> <query>...` SHALL open a copy of the garden, without `.git` and `assets/`, in the Logseq 0.10.15 desktop app with a throwaway home folder, wait until Logseq has parsed the garden, type `[[` and each query into a block, and report for each query the items of Logseq's menu in order, marking the item that makes a new page. The report SHALL go to stdout and to `logseq-menu.md` and `logseq-menu.json` in a new run directory. The task SHALL change no file of the garden.

The app SHALL come from `--app`, otherwise from Logseq.app on macOS, otherwise from the official 0.10.15 Linux release archive pinned in `scripts/parity/logseq-export/source.json`, which SHALL match its pinned SHA-256 before it is unpacked into `~/.cache/logseq-gardener/logseq-app/`. The Node packages SHALL be installed from a committed lockfile.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run parity:menu --garden tests/fixtures/lsp-garden fru`
- **THEN** the report lists `Fruit`, `fru` marked as a new page, `Fruit/Pear`, `Fruit/Apple` and `Fruit/Quince`, in that order

#### Scenario: No Logseq app
- **WHEN** the machine has no Logseq.app, no `--app` is passed and the cache is empty
- **THEN** the task downloads the pinned release archive once, checks its SHA-256 and caches the app for later runs

#### Scenario: Archive digest mismatch
- **WHEN** the downloaded archive differs from its pinned SHA-256
- **THEN** the task stops before it unpacks anything and names the expected and the found digest
