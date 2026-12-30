## 1. Keep the file Logseq reads first

- [x] 1.1 Make `Garden::remove_shadowed_documents` keep the first file in Logseq's read order among files outside the note folders that share a name, and return each removed file with the file that kept the name
- [x] 1.2 Name the kept file in the publish notice and the lookup diagnostic
- [x] 1.3 Update the garden test for two files outside the note folders, and add a test that pages in `pages/` sharing a title all stay

## 2. Name the files in the collision error

- [x] 2.1 Add `files` to `SelectError::Collision` and `SiteError::Collision`, fill it with every file whose title collides, and print the list
- [x] 2.2 Test that the error names every file, for three pages and for a page and a journal

## 3. Preview and checks

- [x] 3.1 Move the preview collision test and `lsg preview help` to pages in `pages/`
- [x] 3.2 Add a publish test for two README files outside the note folders
- [x] 3.3 Run `mise run parity:build` on a copy of logseq-encode-garden

## 4. Language server

- [x] 4.1 Make `GardenIndex` keep the file Logseq reads first among files outside the note folders that share a title, and test that the other file gives the page once the first one goes
