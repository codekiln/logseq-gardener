# Live web view prototype

This throwaway prototype shows a page of a garden in a browser and keeps it in sync with Neovim both ways, without saving. It answers the questions in [Issue #1313 · Explore a live web view that stays in sync with LazyVim](https://github.com/codekiln/logseq-gardener/issues/1313). The findings are on [lsg/Live-Web-View-Prototype](../../logseq-gardener-docs/pages/lsg___Live-Web-View-Prototype.md). Nothing here ships in `lsg`.

## What is here

- `src/main.rs`: Neovim starts this program in place of `lsg lsp`. It starts `lsg lsp`, passes every message through, keeps each open buffer's text, and serves the buffer Neovim changed last to a browser. A browser edit goes back to Neovim as `workspace/applyEdit`.
- `src/page.html`: the browser page. Click a block to edit its Markdown; Enter sends it, Escape cancels.
- `src/bin/measure.rs`: times `lsg`'s real index and renderer on a garden, including rendering a page from new text, which it checks against a fresh preparation of the edited file. The check writes each edited page into the garden and puts it back, so give it a copy.
- `edit.lua`: a headless Neovim that opens a page, starts the prototype and types into the page, logging when.
- `stats.py`: joins the logs into the timings for edits made in Neovim. The timings for a browser edit come from the `web_edit`, `applied` and `outside_change` events in `proxy.jsonl` and `nvim.jsonl`.

## Run it

Build `lsg` and the prototype, and copy a garden into `.try/`, which Git ignores:

```sh
mise run build:release
cargo build --release --manifest-path experiments/live-web-view/Cargo.toml --target-dir target/experiments
git clone --shared "$(ghq list --full-path --exact github.com/codekiln/logseq-encode-garden)" .try/gardens/logseq-encode-garden
```

Time the real renderer. `LSG_LEAVE_OUT` lists page titles to skip, for a garden where two files have the same title, which `lsg preview` also skips:

```sh
LSG_LEAVE_OUT=README target/experiments/release/measure .try/gardens/logseq-encode-garden journals/2026_12_28.md
```

Measure the round trip. Start the headless Neovim, open the address it writes in a browser, then create the `go` file to start typing and the `stop` file to quit:

```sh
run=$PWD/.try/live-web-view/run && mkdir -p "$run"
LSG_LIVE_DIR=$run LSG_LIVE_PAGE=$PWD/.try/gardens/logseq-encode-garden/journals/2026_12_28.md \
  LSG_LIVE_PROXY=$PWD/target/experiments/release/lsg-live-web-view-prototype LSG_LIVE_LSG=$PWD/target/release/lsg \
  nvim --headless --clean -i NONE -n -c "luafile experiments/live-web-view/edit.lua" &
cat "$run/address"         # open it in a browser
touch "$run/go"            # add or remove a letter 30 times, 250 ms apart
python3 experiments/live-web-view/stats.py "$run"
touch "$run/stop"
```

To try it by hand in LazyVim instead, point the language server at the prototype with `cmd = { "<path>/lsg-live-web-view-prototype", "lsp" }` and set `LSG_LIVE_LSG` to the `lsg` to run. Set `LSG_LIVE_PORT` or `LSG_LIVE_ADDR_FILE` too, so you know which address to open: otherwise the address goes only to Neovim's language server log.
