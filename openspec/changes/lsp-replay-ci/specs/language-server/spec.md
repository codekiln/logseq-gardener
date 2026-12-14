## ADDED Requirements

### Requirement: Replay the encode garden in CI

CI SHALL run `mise run lsp:replay` on the encode garden commit that the benchmark jobs pin, on every pull request for which the benchmark jobs run. The job SHALL write the replay's Markdown report to the job summary and upload its JSON results. A miss SHALL NOT fail the job.

#### Scenario: A pull request changes the language server
- **WHEN** a pull request changes code under `crates/`
- **THEN** the `lsp-replay` job runs, and its summary shows the misses by capability and by kind of name

#### Scenario: A pull request changes only documentation
- **WHEN** a pull request changes only files under `logseq-gardener-docs/`
- **THEN** the `lsp-replay` job is skipped, as the benchmark jobs are
