## 1. Memory

- [x] 1.1 Add the scope, heap and memory-size helpers to `common.py`, and boolean flags to `split_options`
- [x] 1.2 Give Logseq's export a heap of 640 MB, or three quarters of a `--full` scope, unless `NODE_OPTIONS` sets one
- [x] 1.3 Stop with a message that names running out of memory, the heap, `--full` and `--memory`
- [x] 1.4 Unit-test the heap, the scope size, the flag splitting and the failure messages

## 2. Tasks

- [x] 2.1 Default `parity:pages` and `parity:logseq-export` to the fixture garden, with `--full` and `--memory` in `#USAGE`
- [x] 2.2 Run `parity:perf --advanced-queries` and `--first-party` in a scope of their own, with `--memory`
- [x] 2.3 Measure both tasks' default runs under a 1 GB limit and record the peaks in the pull request

## 3. Docs

- [x] 3.1 Update `lsg/Ref/Parity-Tasks` and `lsg/How-To/Compare-a-Build-with-Logseq`
