## MODIFIED Requirements

### Requirement: Read journal date formats from the garden

The SDK SHALL read `:journal/page-title-format` and `:journal/file-name-format` from `logseq/config.edn` with the existing bounded EDN reader, defaulting to `MMM do, yyyy` and `yyyy_MM_dd`. When `:journal/page-title-format` is missing or `nil`, the SDK SHALL read the title format from `:date-formatter` before using the default, as Logseq 0.10.15's [`get-date-formatter`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L70-L76) does, whatever order the keys appear in. A date format SHALL support the tokens `yyyy`, `MM`, `M`, `dd`, `d`, `do`, `MMM`, `MMMM`, `E`, `EEE` and `EEEE`, quoted literals and other literal characters. `E` and `EEE` SHALL write the short weekday name and `EEEE` the full name. A setting in use that is not a string, or a pattern with an unsupported token, SHALL fall back to the default and produce a diagnostic naming the setting.

The title format names every journal, with a file or without one; the other page cases in the parity rule do not apply, because the format names no other page.

#### Scenario: Encode garden title format
- **WHEN** `config.edn` sets `:journal/page-title-format "yyyy-MM-dd EEE"`
- **THEN** the title format writes 23 October 2026 as `2026-10-23 Fri`

#### Scenario: Weekday title format from Logseq's settings
- **WHEN** `config.edn` sets `:journal/page-title-format "E, MM/dd/yyyy"`
- **THEN** no diagnostic is produced and the title format writes 23 October 2026 as `Fri, 10/23/2026`

#### Scenario: Default title format
- **WHEN** `config.edn` sets no journal formats
- **THEN** the title format writes 23 October 2026 as `Oct 23rd, 2026` and the file-name format reads `2026_10_23`

#### Scenario: Unsupported token
- **WHEN** `:journal/page-title-format` is `"yyyy QQQ"` or `"EE yyyy"`
- **THEN** the title format is `MMM do, yyyy` and a diagnostic names `:journal/page-title-format`

#### Scenario: Older date-formatter key
- **WHEN** `config.edn` sets `:date-formatter "yyyy-MM-dd"` and no `:journal/page-title-format`
- **THEN** no diagnostic is produced and the title format writes 23 October 2026 as `2026-10-23`

#### Scenario: Newer key wins in either order
- **WHEN** `config.edn` sets both `:date-formatter "yyyy-MM-dd"` and `:journal/page-title-format "E, MM/dd/yyyy"`, in either order
- **THEN** the title format writes 23 October 2026 as `Fri, 10/23/2026`

#### Scenario: Nil newer key
- **WHEN** `config.edn` sets `:journal/page-title-format nil` and `:date-formatter "yyyy-MM-dd"`
- **THEN** the title format writes 23 October 2026 as `2026-10-23`

#### Scenario: Unsupported date-formatter
- **WHEN** `:date-formatter` is `"yyyy QQQ"` and `:journal/page-title-format` is missing
- **THEN** the title format is `MMM do, yyyy` and a diagnostic names `:date-formatter`
