## Context

`mise run parity:pages` and `mise run parity:logseq-export` build Logseq 0.10.15's own export of a garden with `nbb-logseq`, a single Node process that loads every file into a database before it writes the export. `parity:perf --advanced-queries` and `--first-party` build the same export of a copy of the whole garden.

What the runs need, measured on 2026-12-30 on Linux, each in a systemd scope of its own with `MemoryMax=1G` and no swap. "Charged" is the scope's `memory.peak`, which counts page cache; "anonymous" is the largest `anon` value in `memory.stat`, sampled every 0.2 seconds.

| Run | Charged | Anonymous | Result |
| --- | ---: | ---: | --- |
| `parity:pages` on the fixture garden, before | 271 MB | not sampled | passes |
| `parity:pages` on the fixture garden, after | 161 MB | 136 MB | passes |
| `parity:pages --garden logseq-gardener-docs`, after | 389 MB | 258 MB | passes |
| `parity:logseq-export` on the docs graph, before | 1 GB | not sampled | the kernel killed Chromium during the comparison |
| `parity:logseq-export` on the fixture garden, after | 910 MB | 775 MB | finishes; exits 1 on the pages that differ |

On logseq-encode-garden, about 11,600 files, the export died at Node's default heap of about 2 GB with `FatalProcessOutOfMemory` and finished with a heap of 4 GB, as Issue #2078 reports. This change does not rerun it, because it needs more than the 1 GB the agent that wrote the change may use.

The machine's managing agent decided the shape of the fix in Issue #2078's Decision section: the fixture garden by default, a full run on logseq-encode-garden that a person asks for in a systemd scope of its own with a larger limit, and a failure message and `#USAGE` that both say how to ask for it.

## Goals / Non-Goals

**Goals:**

- A parity task run with no arguments stays within an agent's 1 GB budget.
- A full run on a large garden is one flag away, and its memory comes from a scope of its own, not from the agent's.
- Running out of memory produces a sentence that says what happened and which flag fixes it.

**Non-Goals:**

- Lowering the export's own peak on a large garden, such as by loading the garden in parts. The export repeats the Logseq app's first load so it shows what the app shows; changing how it loads would risk that.

## Decisions

**The task starts itself again in the scope.** With `--full`, the task runs `systemd-run --user --scope -p MemoryMax=<memory>` with its own command line and an environment variable that marks it as already in a scope, then exits with the inner run's status. A user scope sits under the user's systemd manager, outside the scope of the agent or shell that started the task, so the larger limit never counts against the agent's. Running the whole task in the scope, not only the Node process, also covers `lsg lsp` and Chromium on a large garden. Without `systemd-run`, as on macOS, the task runs in place with the larger heap.

**Node's heap follows the scope.** Logseq's export gets `--max-old-space-size` set to three quarters of the scope's limit, which leaves room for Node's memory outside its heap and for the rest of the task. A heap already set in `NODE_OPTIONS` stays, so a person can still choose one. The heap goes only to the export's Node process, because `NODE_OPTIONS` would also reach `npm ci`.

**A run without `--full` caps the heap at 640 MB.** With the cap, a garden too large for the budget fails inside V8 with a message the task can read, before the kernel kills a process in the agent's scope. The fixture garden and the docs graph both fit well under it.

**The default garden is the fixture garden for both tasks.** `tests/fixtures/parity-garden` already holds a page for each parity case the harness checks, and `parity:logseq-export` gets the `lsg publish` options its earlier verifications used. The docs graph stays one `--garden logseq-gardener-docs` away, with its `docs:site` options; its comparison needs more than 1 GB because Chromium renders Logseq's whole single-page app.

**`--full` alone means logseq-encode-garden.** That is the large garden the project measures against, found with `ghq` as `parity:build` finds it, and `parity:logseq-export` publishes it with `parity:build`'s options. `--full --garden <path>` runs another large garden in a scope.

**`parity:perf` scopes itself for the two modes that export the whole garden.** `--advanced-queries` and `--first-party` exist to measure the whole garden, so naming the mode is the request for a full run; each takes `--memory` and gives the same out-of-memory message, naming `--memory`.

## Risks / Trade-offs

- [The fixture garden's export comparison peaks near 1 GB, mostly in Chromium.] → It passed with no kill under a 1 GB limit, and Chromium's use depends on the pages compared, which the fixture keeps few.
- [The full run is untested end to end on logseq-encode-garden in this change.] → The scope path ran on the fixture garden with `--full --memory 1G`, and the failure message ran with a small heap on the docs graph. A full run is one command for a person with the memory to spare.
- [A run that dies to the kernel, not V8, shows only that it was killed.] → The message says it most likely ran out of memory and names `--full` or `--memory`.
