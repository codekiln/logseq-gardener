## MODIFIED Requirements

### Requirement: Follow changes on disk

The preview SHALL watch `pages/`, `journals/` and `assets/` and their subfolders and `logseq/config.edn`, and the garden root and each other folder that holds a Markdown file `garden::outside_note_files` lists, without their subfolders, ignoring hidden files and folders and Logseq's `bak` folder. After a change, once no further change has come for 150 ms, it SHALL prepare the garden again, empty its cache and count a new revision, which `GET /_lsg/revision` answers. Until the new preparation finishes it SHALL answer a request it has already answered from memory. A served page's reload script SHALL reload the page when the revision changes.

#### Scenario: A change to the open page

- **WHEN** a client has opened `/Pear/`, and another program writes `- A ripe pear.` to `pages/Pear.md`
- **THEN** `/_lsg/revision` changes, and `/Pear/` then shows `A ripe pear.`

#### Scenario: A change to a README at the root

- **WHEN** the garden holds `README.md` at its root, and another program changes it
- **THEN** `/_lsg/revision` changes
