## 1. Model the batches for titles

- [x] 1.1 Add `FirstLoad::position` and a shared `slash_path`
- [x] 1.2 In `title_spellings::spell_titles_as_logseq`, take a `FirstLoad` and spell each title from the page's own file onward in its batch, with the database's spelling before the batch winning
- [x] 1.3 Rank the files that spell an alias name with no file by `FirstLoad::ranked`
- [x] 1.4 Pass `garden.first_load` from `load_garden`, and an empty load for the preview's single-page check

## 2. Keep the preview right

- [x] 2.1 Prepare the preview again when an edit writes another page's title in a spelling that can respell it

## 3. Tests and checks

- [x] 3.1 Recreate the probe garden in `tests/garden.rs` with the spellings the app showed
- [x] 3.2 Update the tests that asserted the export's one-file order, checking each against the app
- [x] 3.3 Add a preview test for a later file that respells a title
- [x] 3.4 Load the parser check's Logseq side (`graph.cljs`) in the app's batches, as the export's `first_load.cljs` does
- [x] 3.5 Compare the published titles of logseq-encode-garden with the app's export, on main and with this change
