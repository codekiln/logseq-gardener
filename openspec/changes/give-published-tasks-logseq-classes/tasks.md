## 1. Publisher

- [x] 1.1 Wrap a task's first line in a `span` classed with its marker word in lower case, in `render.rs`
- [x] 1.2 Strike `.done`, `.canceled` and `.cancelled` through in `outline.css`, in place of `.task-done`
- [x] 1.3 Update the render and site tests for the new markup

## 2. Browser check

- [x] 2.1 Add `scripts/task-classes/browser.py` and `mise run task-classes:browser-test`, which check the line with and without Logseq's rule in `--stylesheet`
- [x] 2.2 Run it in CI beside the offline browser check

## 3. Documentation

- [x] 3.1 Name Logseq's task classes in `lsg/How To/Customize a Published Site`
- [x] 3.2 Update `lsg/Plugin-System-Analysis`, which says the site's class is not Logseq's
- [x] 3.3 Add a journal entry for the day
