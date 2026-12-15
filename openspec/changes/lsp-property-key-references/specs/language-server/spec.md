## ADDED Requirements

### Requirement: Count a property key as a reference to its page

`GardenIndex::references` for a page SHALL include the key of each property line whose key Logseq 0.10.15 makes that page for, in any letter case: every key except built-in keys and the keys and pages in `:property-pages/excludelist`, and no key when `:property-pages/enabled?` is neither `true` nor `nil`. The hover's reference count SHALL count them. Renaming a page SHALL leave property keys unchanged.

#### Scenario: Blocks that write the key
- **WHEN** a page writes `status:: open` before its first bullet, a block writes `Status:: done`, another block links `[[status]]`, and a client asks for references on `[[status]]`
- **THEN** the answer holds `status`, `Status` and `[[status]]`, and the hover on `[[status]]` says `3 references`

#### Scenario: A built-in key
- **WHEN** a block writes `collapsed:: true`
- **THEN** references on `[[collapsed]]` do not include that line

#### Scenario: Excluded keys and property pages off
- **WHEN** `logseq/config.edn` sets `:property-pages/excludelist [:status]`, or `:property-pages/enabled? false`
- **THEN** references on `[[status]]` hold only `[[status]]`
