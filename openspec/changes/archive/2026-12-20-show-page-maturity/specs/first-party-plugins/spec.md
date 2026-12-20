## MODIFIED Requirements

### Requirement: Plugins shipped inside lsg

`lsg` SHALL ship the first-party plugins `ableton-set`, `page-maturity`, `podcast-episode` and `sequence-header`. Each SHALL have a manifest that passes the checks a `--plugin` manifest passes, with its module and stylesheets built into the `lsg` binary. A turned-on plugin's files SHALL be written to `plugins/<id>/` and listed in `lsg-site.json` as a manifest plugin's are, with the `lsg` version as the plugin's version. A build SHALL read no file outside the garden for a first-party plugin.

#### Scenario: Files written for a turned-on plugin

- **WHEN** a garden turns on `podcast-episode` and is published by `lsg` 0.0.40
- **THEN** the output holds the plugin's module and stylesheet under `plugins/podcast-episode/`, and `lsg-site.json` lists the plugin with version `0.0.40`

#### Scenario: Files absent for a plugin left off

- **WHEN** a garden turns on `sequence-header` only
- **THEN** the output holds no `plugins/podcast-episode/` folder and `lsg-site.json` lists only `sequence-header`
