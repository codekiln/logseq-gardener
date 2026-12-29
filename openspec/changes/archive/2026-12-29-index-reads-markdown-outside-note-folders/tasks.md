## 1. Index

- [x] 1.1 Add `garden::outside_note_files`, the loader's walk with the note folders left out
- [x] 1.2 Read those files in `GardenIndex::load`, hold them in `holds`, and keep the note-folder file's title when titles collide
- [x] 1.3 Add `GardenIndex::refresh_outside`, call it from `refresh_folder` for a folder outside the note folders, and add `outside_folders` for the watchers
- [x] 1.4 Test an outside file as a page, a collision with a note-folder file, the files Logseq or git leave out, and a new file after a refresh

## 2. Watchers

- [x] 2.1 Register `**/*.md` with a client that watches files; watch the root and the outside folders in the server's own watcher
- [x] 2.2 List the outside files again when an unknown Markdown file outside the note folders is reported, and pass over dot-paths
- [x] 2.3 Watch the root and the outside folders in `lsg preview`
- [x] 2.4 Test a README that appears at the root and leaves again, with the client watching and with the server watching

## 3. Check

- [x] 3.1 Run `mise run parity:pages --check` on logseq-encode-garden and confirm completion misses no page
- [x] 3.2 Run `mise run lsp:typing` on logseq-encode-garden and confirm `[[` typing stays within its budget
