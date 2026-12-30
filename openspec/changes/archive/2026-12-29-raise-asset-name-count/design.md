## Context

Logseq 0.10.15's `save-assets!` names a pasted file `<stem>_<ms>_<index>`, where `<index>` is the file's place in one paste, and writes it with the `writeFile` call, which replaces a file that already has the name ([editor.cljs#L1405-L1451](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1405-L1451)). `lsg.addAsset` copies one file per call, always with index `0`, and refuses when the name is taken.

## Goals / Non-Goals

**Goals:**

- Adding the same file twice in one millisecond gives two files and no error.
- No copy ever replaces a file already in `assets/`.

**Non-Goals:**

- Changing `lsg.assetLink`, which writes nothing; the Neovim plugin saves the clipboard image itself.
- Changing the Neovim checks: they pass once the server stops failing.

## Decisions

**Raise the count, keep the earlier file.** On a taken name the server tries `_1`, `_2` and on, and copies to the first free name. Replacing the file, as Logseq does, would lose a different file that happens to have the same stem and millisecond, and `lsg` should never lose a person's file. The count is the part of the name Logseq already varies within one paste, so the name still has Logseq's shape and Logseq reads the link the same way. A setting for Logseq's behavior was not added: replacing a file is data loss, not a preference.

**Create each name only when it is free.** The copy opens its target with create-new, so the operating system refuses a name another copy took a moment before, and the server moves to the next count. Checking first and copying after would leave a gap where two copies pick the same name.

**Give up after a bounded number of names.** The server stops after a fixed number of taken names and answers with the last error, so a folder it cannot use does not keep it trying forever.

## Risks / Trade-offs

- [The name differs from Logseq's in the rare case of a taken name] → Logseq would write over the file there, so a different name is the only way to keep both files.
