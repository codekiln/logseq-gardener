## ADDED Requirements

### Requirement: Record links to asset files

For each document, the index SHALL record every link and image whose destination names a file in the garden's `assets/` folder, in source order, with the source range of the whole link or image and the file's path relative to the garden root. A link in a page property SHALL count, and a link written in code SHALL NOT.

#### Scenario: The ways Logseq reads an asset

- **WHEN** a page holds `![photo](../assets/photo.png)`, `[paper](assets/Papers/paper.pdf)` and `![s](/assets/s.png)`
- **THEN** the page's asset links name `assets/photo.png`, `assets/Papers/paper.pdf` and `assets/s.png`

#### Scenario: A link in a page property

- **WHEN** a page's first line is `cover:: ![c](../assets/cover.png)`
- **THEN** the page's asset links hold that image with `assets/cover.png`

#### Scenario: A link in code

- **WHEN** a page holds an image to `../assets/code.png` inside a code span and another inside a fenced code block
- **THEN** the page has no asset links

### Requirement: Read a destination as Logseq reads an asset

A destination SHALL name a file in `assets/` when it holds no `://` and starts with any run of `.` and `/` followed by `assets/` and a file name. Percent escapes in the destination SHALL be decoded when they spell UTF-8. A destination with a `..` segment after `assets/` SHALL name no file.

#### Scenario: Destinations that name no asset file

- **WHEN** a page holds `[site](https://example.com/assets/a.png)`, `[note](../pages/Note.md)`, `[up](../assets/../logseq/config.edn)` and `[folder](../assets/)`
- **THEN** the page has no asset links

#### Scenario: A percent escape

- **WHEN** a page holds `[a b](../assets/a%20b.png)`
- **THEN** the page's asset link names `assets/a b.png`

### Requirement: A link to a missing asset file is a problem

Among a document's problems, the index SHALL report each recorded asset link whose file does not exist beneath the garden root, as a warning on the whole link or image, with the code `missing-asset` and a message that names the file's path relative to the garden root. The index SHALL ask the file system when the problems are listed, so a file that was created or deleted since the document was read counts as it is on disk.

#### Scenario: An image whose file is gone

- **WHEN** a page holds `![photo](../assets/photo.png)` and `![kept](../assets/kept.png)`, and `assets/` holds only `kept.png`
- **THEN** the page's problems hold one warning whose range is `![photo](../assets/photo.png)` and whose message is `The asset file assets/photo.png does not exist`

#### Scenario: The file appears

- **WHEN** a page's problems hold a warning for `assets/photo.png`, and a file is then written at that path
- **THEN** the page's problems, listed again from the same index, hold no warning for it
