# Contributing

First-time setup: `mise run setup`, once in a fresh clone. It installs the pinned tools, the Git hooks, the generated AI configuration and the Rust dependencies, and it is safe to run again. A new worktree of a set-up clone needs nothing: the clone's Git hooks are shared, and the post-checkout hook generates the AI configuration. Then run `mise run ci`, which runs the same checks as GitHub Actions. List tasks with `mise tasks`; use `mise run <task> --help` for arguments.

To test a change, run `mise run build:release` and then `./target/release/lsg`. In a shell with `mise activate`, under `mise exec` and in mise tasks, a bare `lsg` also runs this checkout's build once it exists. Before then it runs the build of the checkout that contains this worktree, if that checkout has one, and otherwise a globally installed `lsg`. A shell that reaches tools through mise shims always runs the installed `lsg`. `command -v lsg` shows which binary a bare `lsg` runs. To try the build and the Neovim plugin together in LazyVim, run `mise run nvim:try`; [Build and try a change to lsg](.paved/build-and-try/README.md) lists the other commands.

The contributor guides are pages in the documentation graph:

- [lsg/How-To/Contribute-a-Change](logseq-gardener-docs/pages/lsg___How-To___Contribute-a-Change.md) takes a change from its OpenSpec plan to a pull request with a Conventional Emoji title.
- [lsg/Ref/Project-Checks](logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md) lists the checks `mise run ci` runs and the task that runs each one alone.
- [lsg/How-To/Review-Help-Examples](logseq-gardener-docs/pages/lsg___How-To___Review-Help-Examples.md) refreshes the help assessment after a change to the help text.
- [lsg/How-To/Update-Dependencies](logseq-gardener-docs/pages/lsg___How-To___Update-Dependencies.md) keeps the license notices current when a dependency changes.
- [lsg/How-To/Finish-an-OpenSpec-Change-After-Merge](logseq-gardener-docs/pages/lsg___How-To___Finish-an-OpenSpec-Change-After-Merge.md) syncs and archives an OpenSpec change after its implementation merges.
- [lsg/Architecture](logseq-gardener-docs/pages/lsg___Architecture.md) explains how the SDK and the command line divide the work.
- [lsg/Releases](logseq-gardener-docs/pages/lsg___Releases.md) explains how a merged pull request becomes a release.

## Documentation

The documentation is a Logseq graph in `logseq-gardener-docs/`, and `lsg` publishes it as the documentation site. To edit it in Logseq 0.10 desktop, open the graph menu at the top of the left sidebar, choose Add new graph, then Choose a folder, and select `logseq-gardener-docs`. Each page is a file in `logseq-gardener-docs/pages/`. [lsg/How-To/Edit-the-Documentation](logseq-gardener-docs/pages/lsg___How-To___Edit-the-Documentation.md) explains how to name, tag and write a page, and how to turn one of the remaining Markdown documents, such as the parity reports in `docs/parity/`, into pages.

`mise run docs:site` builds `lsg` from the checkout and publishes the graph, with search, into a new folder under `target/docs-site/`; open its `index.html` to read the site. The task fails when `lsg` reports any diagnostic. `mise run docs:check`, which `mise run ci` runs, builds the site the same way, runs the README commands, and checks page tags, the `:hidden` entries of the remaining Markdown documents, and local links.
