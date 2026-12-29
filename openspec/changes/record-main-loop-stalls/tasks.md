## 1. Record stalls

- [ ] 1.1 Add `lua/lsg/stall.lua` with a timer that records ticks 1000 ms or more late, writes a line to `stdpath("log")/lsg-stalls.log`, keeps the session's stalls, and warns once for a stall of 2000 ms or more
- [ ] 1.2 Add the `stall_log` option to `lua/lsg/init.lua`, on by default, and start and stop the watch on `InsertEnter` and `InsertLeave` in buffers with a `logseq_gardener` client
- [ ] 1.3 List the session's stalls in `:checkhealth lsg`, or say there were none

## 2. Test and document

- [ ] 2.1 Add `tests/nvim/stall.lua` to `mise run lsp:nvim-check`: a 1.3 s busy loop in insert mode records one stall with mode `i`, a 300 ms pause records none, normal mode records none, and the health check lists the stall
- [ ] 2.2 Mention the stall log in the user guide where `:checkhealth lsg` is described, and add a journal entry
- [ ] 2.3 Comment on Issue #1638 with what was tried and how to read the log next time
