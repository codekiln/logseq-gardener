tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Ref/Project-Checks]], [[lsg/Ref/Command-Line]]

- # How To Review [[lsg/CLI]] Help Examples
	- ## Overview
		- `mise run clilint:check` checks the behavior of `lsg` automatically, and it reads a saved assessment, [tests/assessments/help.json](https://github.com/codekiln/logseq-gardener/blob/main/tests/assessments/help.json), for the quality of the help examples. The assessment applies only to the help text that Clilint captured for review, the root help `lsg --help`, and CI rejects it when that text changes. After you change the help text in [src/help.rs](https://github.com/codekiln/logseq-gardener/blob/main/src/help.rs), review its examples and refresh the assessment.
		- A change to another command's help, such as `lsg publish help`, leaves the root help and the saved assessment as they were, so `clilint:check` keeps passing. Review that command's examples anyway, and record the review under Recorded reviews.
	- ## Prerequisites
		- A checkout of [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener) with its tools installed by `mise install`. `mise.toml` pins the Clilint revision that `mise install` builds.
		- Clilint's `assess-cli-help` skill, from [codekiln/clilint](https://github.com/codekiln/clilint).
		- The check bundle in `check-bundles/codekiln-help/` includes the hierarchical-help checker, copied from Clilint; [THIRD_PARTY_NOTICES.md](https://github.com/codekiln/logseq-gardener/blob/main/THIRD_PARTY_NOTICES.md) identifies its source.
	- ## Main Steps
		- ### 1. Build lsg
			- Run `mise run build:release`. `mise run clilint:check` checks `./target/release/lsg`.
		- ### 2. Capture a report
			- Capture a Clilint report with the same target and check bundle that `mise run clilint:check` uses: `./target/release/lsg` and [check-bundles/codekiln-help/clilint.toml](https://github.com/codekiln/logseq-gardener/blob/main/check-bundles/codekiln-help/clilint.toml).
		- ### 3. Review the examples
			- Follow the `assess-cli-help` skill to review the captured examples, and update `tests/assessments/help.json` with the result.
		- ### 4. Check the assessment
			- Run `mise run clilint:check` again. Every check must pass at the standard's full score.
			- **If `clilint:check` rejects the assessment after a help change**, the saved assessment describes the old help text. Review the examples again from step 2.
	- ## Recorded reviews
	  collapsed:: true
		- Reviews of changes to the publishing help:
			- `--search`: the publication usage includes `--search`, and its behavior explains how search artifacts are generated and loaded on demand. The existing copyable publication example stays valid with search omitted. [[lsg/Ref/Static-Search-Data]] holds the search API details and exclusions.
			- `--timings`: the publication usage includes `--timings`, and the output section says where the phase times go in human and JSON output. The help examples are unchanged. [[lsg/Ref/Publication-Speed]] names the phases and what they measure.
			- `--readable-urls`: the publication usage includes `--readable-urls`, and the behavior section describes the folder layout, what stays at the output root and which titles fail before output creation. The help examples are unchanged. [[lsg/Ref/Publish-Options]] describes the option, its layout and its title rules.
			- `--readable-urls` titles that keep their digest file: the behavior section says a title that cannot be a path keeps its `p-<digest>.html` file with a diagnostic, and only path collisions fail before output creation. The examples and the root help that Clilint captures are unchanged, so the saved assessment still applies.
			- `--readable-urls` folders spelled in different letter case: the behavior section says such a folder gets one spelling, the title of the page it holds or else the first in sort order. The examples and the root help that Clilint captures are unchanged, so the saved assessment still applies.
			- `--readable-urls` canonical links: the behavior section says each page names its own address in a canonical link, relative to the site root, and a `--homepage` page names the site root. The examples and the root help that Clilint captures are unchanged, so the saved assessment still applies.
			- Documentation links: the publishing help names the site pages that hold its details, such as `lsg/Ref/Static-Search-Data`, by title and URL, where it named files under `docs/` before. The examples and the root help that Clilint captures are unchanged, so the saved assessment still applies. [[lsg/How-To/Link-CLI-Help-to-a-Docs-Page]] describes the links.
			- Installable sites: `lsg publish help` has a new Installable sites section, `installable-sites`, that describes `:lsg/install`, shows one example key and names [[lsg/Ref/Install-Options]] with its URL. The usage line and the examples are unchanged, and the root help that Clilint captures is unchanged, so the saved assessment still applies.
			- Offline reading: `lsg publish help` has a new Offline reading section, `offline-reading`, that describes `:lsg/offline`, its two values and the files it writes, and names [[lsg/Ref/Offline-Options]] with its URL. The usage line and the examples are unchanged, and the root help that Clilint captures is unchanged, so the saved assessment still applies.
			- Favicons: `lsg publish help` has a new Favicons section, `favicons`, that describes `:lsg/favicon`, shows one example key, lists the files it writes and names [[lsg/Ref/Favicon-Options]] with its URL. The usage line and the examples are unchanged, and the root help that Clilint captures is unchanged, so the saved assessment still applies.
			- Journal limitation: the limitations section says journals are skipped and counted without `--journals`, and that with it a journal whose file name is not a date is skipped with a diagnostic. It no longer says journals are always skipped. The examples and the root help that Clilint captures are unchanged, so the saved assessment still applies.
		- Review of the language server help:
			- `lsg lsp`: the root help lists `lsp` among its commands and says what it reads and where its exits are listed, so the saved assessment was refreshed for the new root help; its outline and section examples are unchanged. `lsg lsp help` has one example, the Neovim lines that start the server for a Markdown buffer inside a garden, followed by what they do and the page that holds the full configuration, [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]].
