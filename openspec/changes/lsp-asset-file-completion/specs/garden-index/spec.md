## MODIFIED Requirements

### Requirement: Completion context from the text around the cursor

The SDK SHALL read a document's text and a UTF-8 offset and report what is being typed at the offset, using only the text of the offset's line and the lines above it. The context SHALL name its kind, the text typed so far, and the range of source that a chosen candidate replaces. The kinds are:

- a page link, when a `[[` before the offset on the same line has no `]]` between it and the offset; this includes `{{embed [[` and `#[[`;
- a block reference, when a `((` before the offset on the same line has no `))` between it and the offset; this includes `{{embed ((`;
- a tag, when a `#` at the start of the line or after a space, a tab or `(` is followed by text without a space up to the offset;
- a property value, when the line holds `key::` followed by a space before the offset;
- a property key, when the offset follows only the line's indentation and the characters of a property key, on a line where Logseq reads properties: before the page's first bullet, or beneath a bullet with only property lines between them;
- an asset file, when the text between the last `](` before the offset on the same line and the offset holds no white space, no `)` and no `://`, and starts with any run of `.` and `/` followed by `assets/`.

When more than one kind applies, an asset file SHALL win, then an open `[[` or `((`, the later of the two when both are open. The replaced range SHALL start after the opening `[[`, `((` or `#`, after `assets/`, or at the start of the key or value. It SHALL extend past the offset over the rest of the name and a closing `]]` or `))` when the closing pair follows on the same line with no bracket of its kind between. For a property key it SHALL extend over the rest of the key, the `::` and the spaces after it. For an asset file it SHALL extend over the rest of the destination, up to white space or `)`, and over a `)` that follows directly. The SDK SHALL report no context elsewhere.

#### Scenario: A half-typed page link

- **WHEN** the text is `- See [[Fru` and the offset is at its end
- **THEN** the context is a page link, the typed text is `Fru`, and the replaced range is `Fru`

#### Scenario: A closing pair after the cursor

- **WHEN** the text is `- See [[Fru]] today` and the offset is after `Fru`
- **THEN** the replaced range is `Fru]]`

#### Scenario: A tag

- **WHEN** the text is `- Cake #swe` and the offset is at its end
- **THEN** the context is a tag and the typed text is `swe`

#### Scenario: A block embed

- **WHEN** the text is `- {{embed ((pear))}}` and the offset is after `pear`
- **THEN** the context is a block reference, the typed text is `pear`, and the replaced range is `pear))`

#### Scenario: A property key and a property value

- **WHEN** the line beneath a bullet is `  ty` with the offset at its end, and another line is `  type:: rec` with the offset at its end
- **THEN** the contexts are a property key with the typed text `ty` and a value of the property `type` with the typed text `rec`

#### Scenario: An asset destination

- **WHEN** the text is `- ![photo](../assets/pho` and the offset is at its end
- **THEN** the context is an asset file, the typed text is `pho`, and the replaced range is `pho`

#### Scenario: A closing parenthesis after the cursor

- **WHEN** the text is `- See [paper](assets/paper.pdf) today` and the offset is after `pap`
- **THEN** the context is an asset file, the typed text is `pap`, and the replaced range is `paper.pdf)`

#### Scenario: A destination outside assets

- **WHEN** the text is `- [site](https://example.com/assets/` or `- [note](../pages/` and the offset is at its end
- **THEN** there is no context

#### Scenario: Prose

- **WHEN** the text is `- An apple is red` and the offset is at its end
- **THEN** there is no context

## ADDED Requirements

### Requirement: List the files beneath the assets folder

The index SHALL list every file beneath the garden's `assets/` folder as its path from that folder, with `/` between the names, in alphabetical order. It SHALL read the folder each time it is asked. It SHALL read a folder that a symlink supplies, and SHALL read a folder once when a symlink leads back to it. It SHALL leave out a file whose name starts with a dot and a file whose name ends in `.dvc`. A garden without the folder SHALL have no asset files.

#### Scenario: Files, subfolders and left-out files

- **WHEN** `assets/` holds `photo.png`, `Papers/paper one.pdf`, `.remote/music/take.mp3`, `big.wav.dvc` and `.gitignore`
- **THEN** the asset files are `.remote/music/take.mp3`, `Papers/paper one.pdf` and `photo.png`

#### Scenario: A file written after the index was loaded

- **WHEN** another program writes `assets/new.png` after the index was loaded
- **THEN** the next listing holds `new.png`

#### Scenario: A symlink that leads back

- **WHEN** `assets/again` is a symlink to `assets/` and `assets/music` is a symlink to a folder that holds `take.mp3`
- **THEN** the asset files hold `music/take.mp3` and each file of `assets/` once

### Requirement: Asset file candidates

For an asset file context, the index SHALL offer the asset files whose path matches the typed text without regard to letter case, after decoding the percent escapes of the typed text when they spell UTF-8. A path equal to the typed text SHALL come first, then the paths that start with it, then the other fuzzy matches by score, and equal ranks SHALL be in alphabetical order. Empty typed text SHALL match every file. The list SHALL be cut at the limit and reported as partial when it was cut.

#### Scenario: A start comes before another match

- **WHEN** `assets/` holds `photo.png`, `photo.png.bak` and `Trip/photo.png`, and the typed text is `PHOTO.png`
- **THEN** the candidates are `photo.png`, `photo.png.bak` and `Trip/photo.png`, in that order

#### Scenario: A cut list

- **WHEN** eight asset files match and the limit is three
- **THEN** the list holds three candidates and is partial

### Requirement: Write an asset file as a link destination

Each asset file candidate's label SHALL be the path as it is on disk. Its inserted text SHALL be the path with each white space character, `(`, `)` and `%` written as percent escapes, followed by `)`. Its filter text SHALL be the inserted text without that `)`.

#### Scenario: A name with a space

- **WHEN** `assets/` holds `Papers/paper one (v2) 100%.pdf` and the typed text is `Papers/paper%20o`
- **THEN** the candidate's label is `Papers/paper one (v2) 100%.pdf`, and it inserts `Papers/paper%20one%20%28v2%29%20100%25.pdf)`, a destination that names that file
