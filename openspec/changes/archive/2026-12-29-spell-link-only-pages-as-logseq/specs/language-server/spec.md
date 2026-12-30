## MODIFIED Requirements

### Requirement: Namespace macro lists pages that only links name

Hover on a `{{namespace …}}` macro SHALL also list each page name under the namespace that a page link, tag or property value in the garden writes and that no page has as its title, and each namespace parent of that name below the namespace. Each such name SHALL take the spelling Logseq 0.10.15 keeps, as the requirement "Offer pages that only references create" in `garden-index` gives it, without the slash Logseq drops from each end. A name with a space at either end SHALL stay out. Find references SHALL give such a name no location unless it leads to a page's file, and SHALL list each file once.

#### Scenario: A linked page and its namespace parent

- **WHEN** the garden holds `Fruit/Apple`, `Fruit/Apple/Red Delicious` and `Fruit/Pear`, a page writes `#[[fruit/stone/Plum]]`, `[[Fruit/Quince]]` and `tags:: [[Fruit/Fig]]`, and a client hovers `{{namespace Fruit}}`
- **THEN** the value is `Namespace **Fruit**`, a blank line, and `- Apple`, `  - Red Delicious`, `- Fig`, `- Pear`, `- Quince`, `- stone`, `  - Plum` on lines of their own

#### Scenario: A namespace that only links name

- **WHEN** no page starts with `Nuts/`, a page writes `[[Nuts/Walnut/]]`, and a client hovers `{{namespace Nuts}}`
- **THEN** the value is `Namespace **Nuts**`, a blank line, and `- Walnut`

#### Scenario: A linked alias leads to its page's file once

- **WHEN** `Fruit/Pear` writes `alias:: Fruit/Perry`, a page writes `[[Fruit/Perry]]`, and a client asks for references on `{{namespace Fruit}}`
- **THEN** hover lists `Perry`, and the answer holds the start of `pages/Fruit___Pear.md` once

#### Scenario: References leave linked pages out

- **WHEN** a client asks for references on `{{namespace Fruit}}` in the garden of the first scenario
- **THEN** the answer holds the starts of `pages/Fruit___Apple.md`, `pages/Fruit___Apple___Red Delicious.md` and `pages/Fruit___Pear.md`, in that order

#### Scenario: Two files spell a linked page differently

- **WHEN** `journals/2025_01_01.md` writes `[[Fruit/Date]]`, `journals/2026_01_01.md` writes `[[fruit/date]]`, and a client hovers `{{namespace Fruit}}`
- **THEN** the list holds `- date`, the spelling of the newer journal, which Logseq reads first
