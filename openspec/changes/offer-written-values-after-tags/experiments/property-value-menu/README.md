# Logseq's property value menu

`propmenu.mjs` opens a garden in the Logseq 0.10.15 desktop app headless, types `::`, a key, Enter and some text into a new block for each case, and prints the key menu and the value menu as JSON. It answered what Logseq's menu shows after `tags::` and `alias::` for this change's design.

`propmenu.mjs` saves the block it types for each case into the garden copy, so a later case sees the values an earlier case typed. Give each run a fresh copy of the garden.

Run it from a folder where `npm ci` has installed the `package.json` of `scripts/parity/logseq-menu/`:

```sh
node propmenu.mjs <Logseq executable> <empty HOME> <copy of a garden>
```

`mise run parity:menu` downloads the app once into `~/.cache/logseq-gardener/logseq-app/`.
