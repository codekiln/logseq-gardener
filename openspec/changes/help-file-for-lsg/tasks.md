## 1. Sources in the docs graph

- [ ] 1.1 Complete the `:Lsg` command table of `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` with every subcommand the plugin has
- [ ] 1.2 Give every option of `require("lsg").defaults` a bullet in that page's option list, `cmd` included

## 2. Generator and checks

- [ ] 2.1 Add the help generator to `scripts/docs.py`, with `--write-help`, reading the plugin's keys, subcommands and options from headless Neovim
- [ ] 2.2 Add `.mise/tasks/nvim/help`, and write `doc/lsg.txt`
- [ ] 2.3 Make `docs:check` fail when `doc/lsg.txt` is out of date, when an entry has no text, and when a tag does not open with `:help`
- [ ] 2.4 Add `/doc/tags` to `.gitignore`

## 3. Docs

- [ ] 3.1 Update the Help page of the Logseq Desktop in Neovim audit and the cheat sheet for `:help lsg`
- [ ] 3.2 Add the docs journal entry for #1197

## 4. Check

- [ ] 4.1 Try `:help lsg` and a few tags in `mise run nvim:try`
- [ ] 4.2 `mise run docs:check` passes and `openspec validate --strict` passes
