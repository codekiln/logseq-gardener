## MODIFIED Requirements

### Requirement: Budget rows for every first-party plugin

`scripts/parity/budgets.toml` SHALL hold a `[plugins.<id>]` table for every first-party plugin with `script_styles_gzip_kb`, `page_growth_gzip_kb`, `phone_heap_growth_mb` and `build_ms_per_page`. A test SHALL fail when a shipped plugin has no table or a table lacks a key. `parity:budgets` and `parity:build-bench` SHALL check the rows they measure in CI.

#### Scenario: Plugin without a table

- **WHEN** a first-party plugin is added to `lsg` without a `[plugins.<id>]` table
- **THEN** `mise run test` fails and names the plugin

#### Scenario: Module over budget

- **WHEN** `podcast-episode`'s module and stylesheet grow past 8 KB gzip
- **THEN** `mise run parity:budgets` fails and names the plugin and the row

#### Scenario: Slow build step

- **WHEN** a copy of the pinned encode garden with the plugin turned on builds more than 0.05 ms per published page slower than a copy without the key, as the median over paired rounds
- **THEN** `parity:build-bench` in CI fails and names the plugin
