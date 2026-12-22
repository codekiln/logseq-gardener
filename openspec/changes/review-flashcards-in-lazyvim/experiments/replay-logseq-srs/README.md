# Replay Logseq 0.10.15's flashcard scheduler

`replay.cljs` prints the regression vectors in
`crates/logseq-gardener-sdk/tests/fixtures/logseq-srs-0.10.15.json`. It reads the scheduling
functions of Logseq 0.10.15 word for word from `srs.cljs`, runs them with nbb (ClojureScript on
Node, so the numbers are JavaScript's), and records each score's input and result.

```sh
gh api 'repos/logseq/logseq/contents/src/main/frontend/extensions/srs.cljs?ref=0.10.15' \
  -H 'Accept: application/vnd.github.raw' > srs.cljs
npx -y nbb@1.3.204 replay.cljs srs.cljs > logseq-srs-0.10.15.json
```

The vectors were generated from `srs.cljs` blob `114d951d` at tag `0.10.15` (commit `03bcefbd`).

The SDK's test replays each case and compares the interval, repeats, ease factor and matrix.
