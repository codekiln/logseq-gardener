## MODIFIED Requirements

### Requirement: Explicit namespace inclusion

The SDK SHALL select a logical page identity only when it equals an included namespace root or is its slash-separated descendant. Matching SHALL compare lookup keys, as Logseq 0.10.15's namespace tree does: each name lower-cased and NFC-normalized, keeping the spaces at the ends of its segments. An empty inclusion list SHALL select nothing, unless the policy selects every page as the requirement "Select every page" defines.

#### Scenario: Namespace boundary

- **WHEN** the included root is `My/AI`
- **THEN** `My/AI` and `My/AI/Rule` are selected and `My/AIM` is not

#### Scenario: Empty inclusion

- **WHEN** the policy has no included roots and does not select every page
- **THEN** every page is unselected

#### Scenario: Logical Unicode identity

- **WHEN** the included root is `研究/庭` and the candidate is `研究/庭/花`
- **THEN** the page is selected without treating its name as a filesystem path

#### Scenario: Case distinction

- **WHEN** the included root is `My/AI` and the candidates are `my/ai` and `MY/ai/Rule`
- **THEN** both candidates are selected under those names

#### Scenario: Unicode normalization

- **WHEN** the included root is `Café`, with a composed `é`, and the candidate is `cafe` followed by a combining acute accent, then `/Menu`
- **THEN** the candidate is selected

### Requirement: Exclusion precedence

The SDK SHALL exclude a namespace root and all descendants even if an inclusion would select them. An excluded root SHALL match by lookup key, as an included root does. Reordering or duplicating selectors SHALL NOT change the result.

#### Scenario: Nested exclusion

- **WHEN** `My` and `My/Private/Public` are included and `My/Private` is excluded
- **THEN** `My/Private`, `My/Private/Note`, and `My/Private/Public` are unselected while `My/AI` remains selected

#### Scenario: Exclusion in another letter case

- **WHEN** `My` is included and `my/private` is excluded
- **THEN** `My/Private/Note` and `my/PRIVATE` are unselected while `My/AI` remains selected
