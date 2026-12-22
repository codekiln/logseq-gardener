# Replay Logseq 0.10.15's flashcard scheduler

`replay.cljs` runs Logseq 0.10.15's scheduling functions, read word for word from `srs.cljs`, under nbb, which runs ClojureScript on Node, so the numbers are JavaScript's. It prints each score's input and result, and those results are the test cases in `crates/logseq-gardener-sdk/tests/fixtures/logseq-srs-0.10.15.json`.

```sh
gh api 'repos/logseq/logseq/contents/src/main/frontend/extensions/srs.cljs?ref=0.10.15' \
  -H 'Accept: application/vnd.github.raw' > srs.cljs
npx -y nbb@1.3.204 replay.cljs srs.cljs > logseq-srs-0.10.15.json
```

The test cases came from [`srs.cljs` at tag `0.10.15`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs), which is [commit 03bcefbd](https://github.com/logseq/logseq/commit/03bcefbdf87458f87499abb988ac3b9fac2c07d8) of Logseq.

The SDK's test replays each case and compares the interval, repeats, ease factor and matrix.
