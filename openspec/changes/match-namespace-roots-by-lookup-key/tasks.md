## 1. Selection

- [x] 1.1 Store each included and excluded root's lookup key in `NamespaceSelection`, and compare it with the candidate's key
- [x] 1.2 Test the "Case distinction", "Unicode normalization" and "Exclusion in another letter case" scenarios, and that `Obsidian /Q` stays outside `Obsidian`
- [x] 1.3 Update the module and constructor docs in `publishing.rs`

## 2. Docs

- [x] 2.1 Say that selection ignores letter case in `lsg/Ref/Selection-and-Visibility`, `lsg/How-To/Publish-Selected-Namespaces` and `lsg/Tutorial/Publish-Part-of-a-Public-Garden`

## 3. Check

- [x] 3.1 Search completion, hover, definition, references, the `{{namespace}}` hover, the publisher and the parity tasks for a letter-for-letter namespace comparison, and fix each or open a `parity` issue
