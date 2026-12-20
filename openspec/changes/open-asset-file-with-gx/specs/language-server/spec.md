## ADDED Requirements

### Requirement: Link a file in assets/ for gx

For `textDocument/documentLink`, the server SHALL also answer one link for each link or image whose destination Logseq reads as a file of the garden's `assets/` folder and whose file exists. The link SHALL cover the whole link or image, target the file's `file:` URI and have the tooltip `Open assets/<path>`. A link whose file does not exist SHALL get no document link.

#### Scenario: A link and an image to the same file

- **WHEN** a page holds `[the report](../assets/report.pdf)` and `![](../assets/report.pdf)`, the file `assets/report.pdf` exists, and a client asks for document links
- **THEN** the answer holds one link for each, both targeting the URI of `assets/report.pdf`, the first with the tooltip `Open assets/report.pdf`

#### Scenario: A file that does not exist

- **WHEN** a page holds `[file](../assets/gone.pdf)` and `assets/gone.pdf` does not exist
- **THEN** the answer holds no link for it
