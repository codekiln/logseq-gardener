tags:: [[Diataxis/Reference]]
see-also:: [[lsg/How-To/Publish-Selected-Namespaces]], [[lsg/Ref/Command-Line]], [[lsg/Ref/Site-Manifest]]

- # Publish Options Reference
	- ## Overview
		- `lsg publish` reads a Logseq garden and writes its selected namespaces as a static website into a new directory, using the Rust SDK. This page lists the command's options, its output directory rules, the report it prints, its exit codes and the folder layout that `--readable-urls` writes. [[lsg/Ref/Command-Line]] describes the rules that every `lsg` command shares.
		- ```sh
		  lsg publish --graph PATH --output PATH --filename-format legacy|triple-lowbar \
		    [--include NAMESPACE]... [--include-tag TAG]... [--include-all] [--exclude NAMESPACE]... [OPTIONS]
		  ```
		- Run `lsg publish help` to read the command's documentation offline.
		- A garden's own `logseq/config.edn` also holds keys that `lsg publish` reads, with no command-line option: `:lsg/plugins` turns on first-party plugins, [[lsg/Ref/First-Party-Plugins]] describes it, `:lsg/install` makes the site installable as an app, which [[lsg/Ref/Install-Options]] describes, `:lsg/offline` lets readers keep pages for offline reading, which [[lsg/Ref/Offline-Options]] describes, `:lsg/redirects` lists the old names of renamed pages, as the section "Redirects from renamed pages" below describes, and `:lsg/hierarchy-rows` chooses which rows the Hierarchy section lists: `:logseq`, the default, lists every namespace page as Logseq does, and `:with-files` lists only pages with a file, as [[lsg/Ref/Logseq-Compatibility/Hierarchy]] describes. `lsg publish` ignores `:lsg/live-plugins`, which loads a garden's own plugins in the live web view only, as [[lsg/Ref/Plugin-Host-API]] describes.
	- ## Options
		- | Option | Meaning |
		  | --- | --- |
		  | `--graph PATH` | Required. The root folder of the garden. |
		  | `--output PATH` | Required. A new directory to publish into, as Output directory below describes. |
		  | `--filename-format FORMAT` | Required. `triple-lowbar` when the garden's `logseq/config.edn` sets `:file/name-format :triple-lowbar`, and `legacy` for Logseq's default file name format. [[lsg/Ref/Page-Titles]] describes how each format gives a page its title. |
		  | `--include NAMESPACE` | Selects a namespace and its descendants. Repeat it to select more namespaces. With no `--include`, `--include-tag` or `--include-all`, no page is selected, and the index lists only the journals that `--journals` publishes. |
		  | `--include-all` | Selects every page. `--exclude` still applies, and `--include` adds nothing. Add `--journals` to publish the journals too. |
		  | `--include-tag TAG` | Also selects each page whose first block's `tags::` names `TAG`, in any letter case or through an alias of `TAG`'s page. Repeat it to select more tags. It selects only the tagged pages, not the pages under them, and `--exclude` still applies. |
		  | `--exclude NAMESPACE` | Removes a namespace and its descendants from the selection. Repeat it to remove more namespaces. An exclusion always wins over an inclusion. |
		  | `--homepage TITLE` | Renders the selected page or alias `TITLE` at `index.html`. |
		  | `--journals` | Publishes every file under `journals/` as a page, with Logseq's journals feed. |
		  | `--search` | Writes the search files and shows the search button on every page. |
		  | `--stylesheet PATH` | Copies a CSS file to `custom.css` and loads it after the built-in styles. |
		  | `--plugin PATH` | Adds the site plugin whose manifest is `PATH`. Repeat it to add more plugins. |
		  | `--readable-urls` | Writes each page to a folder named by its title, as Readable URLs below describes. |
		  | `--redirect-old-urls` | Keeps links to old page addresses working, as Old URL redirects below describes. |
		  | `--timings` | Also reports how long each publication phase took. |
		  | `--format json` | Prints the report as one JSON document. |
		- [[lsg/Ref/Selection-and-Visibility]] describes how `--include`, `--include-tag` and `--exclude` match pages and which selected pages are published.
		- [[lsg/How-To/Customize-a-Published-Site]] describes `--homepage`, `--journals`, `--search` and `--stylesheet`, and [[lsg/Ref/Site-Navigation]] describes the journals feed.
		- [[lsg/How-To/Add-a-Site-Plugin]] describes `--plugin`, and [[lsg/Ref/Plugin-Host-API]] lists the manifest fields.
		- [[lsg/Ref/Static-Search-Data]] describes the files that `--search` writes, and [[lsg/Ref/Search-Dialog]] describes the dialog.
	- ## Output directory
		- `--output` names a directory that does not exist yet, whose parent exists, outside the source garden. Use a fresh directory for each run. `lsg publish` refuses a directory that already exists, so files of pages excluded since an earlier run never stay in the new site.
		- `lsg publish` reads the garden and leaves every source file unchanged.
		- Invalid options, an invalid stylesheet, a rejected plugin manifest, a failing build plugin, a missing or ambiguous homepage, duplicate selected titles and the title problems that `--readable-urls` reports stop the build before it creates the output directory.
		- A file system write failure during the build may leave partial output in the newly created directory. Fix the error, then publish into a fresh directory.
	- ## Report
		- Without `--format json`, standard output holds one line with the counts and the path of the index:
		- ```text
		  Published 12 pages, 0 journals, 2 reference-only pages and 3 assets; withheld 1 pages; skipped 0 journals; 2 diagnostics. Open /tmp/site/index.html
		  ```
		- Standard error holds the diagnostics, one per line: the source file, a colon and the message. A diagnostic names an unsupported construct, an unresolved or ambiguous reference, a withheld page or another problem that leaves the site complete. Diagnostics stay out of the published site. To keep them, redirect standard error, such as `2> /private/tmp/garden-site-report.txt`.
		- With `--format json`, standard output holds one JSON document:
		- | Field | Value |
		  | --- | --- |
		  | `format_version` | `1` |
		  | `command_path` | `["publish"]` |
		  | `pages` | Selected page files, not counting journals, generated namespace pages and the index. |
		  | `journals` | Published journal files. |
		  | `reference_only_pages` | Pages with no file that the build publishes because published blocks link, tag or list them, such as `[[Deno Deploy]]` when no file holds `Deno Deploy`. Not counted in `pages` or `journals`. |
		  | `assets` | Distinct asset files copied from the garden. A `--stylesheet` file is not counted. |
		  | `withheld_pages` | Selected pages that the visibility rules withhold. A diagnostic names each one. |
		  | `skipped_journals` | Journals left out: every journal without `--journals`, and journal files whose names are not dates. |
		  | `diagnostic_count` | The number of diagnostics on standard error. |
		  | `output_directory` | The `--output` path. |
		  | `index_path` | The path of `index.html`. |
		  | `timings` | With `--timings`, a list of `{"phase": NAME, "ms": MILLISECONDS}`. |
		  | `total_ms` | With `--timings`, the total time in milliseconds. |
		- Paths accept native operating system arguments. `output_directory` and `index_path` are display strings of those paths.
		- `--timings` reports the phases `read` (finding and reading source files and checking options), `parse`, `index` (selection, names, references, queries and search records), `plugins` (waiting for build plugins), `render` (page and list documents), `history` (waiting for the git history read), `search` (search files), `graph` (waiting for graph layouts and neighbourhoods) and `write`, each in milliseconds, rounded to one decimal place. A waiting phase measures only the time the publisher waited for work that ran alongside other phases. Without `--format json`, the timings are a line on standard error: `Timings in milliseconds: read 12.3, parse 45.6, ...; total 210.4`. `--timings` changes no published file. [[lsg/How-To/Measure-Performance]] shows how to use it, and [[lsg/Ref/Publication-Speed]] records measured builds.
	- ## Exit codes
		- | Code | Meaning |
		  | --- | --- |
		  | 0 | Publication completed, with or without diagnostics. |
		  | 1 | Publication failed. Standard output is empty and standard error names the problem. |
		  | 2 | Invalid arguments or namespace selectors. Standard output is empty. |
		- A namespace selector is invalid when it is empty, has an empty segment, has whitespace around a segment or contains a control character.
	- ## Readable URLs
		- By default, `lsg publish` writes each page to `p-<digest of its title>.html` beside `index.html`. With `--readable-urls`, it writes each page, journal and namespace page to a folder named by its title, and links to that folder:
		- ```sh
		  lsg publish --graph /path/to/garden --output /tmp/new-site --filename-format triple-lowbar --include GitP --readable-urls
		  ```
		- | Page title | File | Link and `lsg-site.json` `url` |
		  | --- | --- | --- |
		  | `GitP/A/Session/26/10/20-Tue` | `GitP/A/Session/26/10/20-Tue/index.html` | `GitP/A/Session/26/10/20-Tue/` |
		  | `Notes/Q&A: 2026` | `Notes/Q&A: 2026/index.html` | `Notes/Q%26A%3A%202026/` |
		  | `2026-10-23 Fri`, a journal | `2026-10-23 Fri/index.html` | `2026-10-23%20Fri/` |
		- Each segment of a link keeps ASCII letters and digits, `-`, `.`, `_` and `~`, and percent-encodes every other character as UTF-8.
		- The home page, All pages, the journals feed and the graph view stay at the output root under the names they have without the option. A `--homepage` page is written both to `index.html` and to its own folder.
		- Rust callers set `SiteOptions::page_urls` to `PageUrls::Readable`. `page_urls::readable_url` gives the link of any title.
		- Every page in a folder carries a `<base>` element that points at the site root, so its links, assets, scripts and search results resolve as they do from `index.html`. The site works from a static server under any path, such as `https://example.org/logseq-gardener/`, and from disk.
		- Each page, journal, namespace page and reference-only page names its own address in `<link rel="canonical" href="<link>">`, such as `GitP/A/Session/`, so search engines and feed readers settle on one address when old links redirect to the page. The link sits after `<base>`, so it resolves to the page's full URL under any server path. The `--homepage` page names the site root, `./`, from `index.html` and from its folder. All pages, the journals feed and the graph view carry no canonical link, and without `--readable-urls` no page carries one.
		- A browser shows a folder listing for a `file://` link that ends in `/`, so pages add `index.html` to such a link as the reader follows it. With JavaScript turned off, open `index.html` from the listing.
		- ### Titles that keep their digest file
			- A page whose title cannot be a path keeps its `p-<digest of its title>.html` file at the output root, and every link, search result and graph node opens it there. The build reports a diagnostic that names the page, the problem and the file. A title cannot be a path when:
				- A segment is empty, `.` or `..`, starts or ends with whitespace, or is longer than 255 bytes in UTF-8. A literal slash in a title, stored as `%2F` in the file name, splits it into segments, so `Notes/Q/Rename with /rename` has the segment `Rename with `, which ends with a space.
				- The title contains a backslash or a control character.
			- To give such a page a folder, rename it or give it a `title::` property, then publish again.
		- ### Folders spelled in different letter case
			- Logseq treats `CLAUDE` and `Claude` as one page, so the pages `CLAUDE` and `Claude/Artifact` are a parent and its child. macOS and Windows file systems also treat the two spellings as one folder.
			- Each such folder gets one spelling, and every page inside it uses that spelling in its URL. The folder takes the title of the page it holds, so `Claude/Artifact` is written to `CLAUDE/Artifact/index.html`. A folder that holds no page takes the spelling that sorts first, so `tmux/Session/Picker` and `tmux/session/Window` share `tmux/Session/`.
			- Page titles keep their own spelling everywhere else, such as headings, search results and the graph.
		- ### Titles that stop the build
			- The build stops before it creates the output directory, and names the pages, when two pages would share a path:
				- Two titles differ only in letter case or Unicode normalization, as `Tools/Vim` and `tools/vim` do. macOS and Windows file systems treat those as one path.
				- A title's last segment is `index.html` and its parent is also a page.
				- A title's first segment is a file or folder that the build writes at the output root, such as `assets`, `graph.html` or `lsg-site.json`.
			- Rename the page, or give it a `title::` property, then publish again.
			- Windows also refuses `<`, `>`, `:`, `"`, `|`, `?` and `*` in file names. A readable build on Windows stops at the first title with one of them, names the path it could not write, and can leave partial output.
		- ### Keep page names URL-safe
			- To keep every page's link free of percent escapes, such as the `%20` in `Notes/Q%26A%3A%202026/`, add this line inside the map in `logseq/config.edn`:
			- ```clojure
			  :lsg/url-safe-page-names true
			  ```
			- `lsg publish` then reports a diagnostic for each published page whose name has a character other than letters, digits, `-`, `.`, `_` and `~`, a segment that starts with `.`, or an `_` beside a `/`. The diagnostic names the page, what makes the name unsafe and a suggested name, such as `Pear-tart` for `Pear tart`. A letter outside ASCII, such as `é`, is allowed.
			- The check covers pages with a file, namespace pages the build makes, and pages that exist only because a link, a tag or a property value names them. It skips journals, whose names come from `:journal/page-title-format`, and aliases, because a link to an alias opens the page the alias belongs to. The check only reports: every page and every address stays as it was.
			- `lsg publish` counts these diagnostics in the `diagnostic_count` of its JSON report, so a CI job that fails when that count is above zero now fails on a page with a space in its name. The same line turns on the warning in `lsg lsp`; see Keep page names URL-safe in [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]].
	- ## Old URL redirects
		- `--redirect-old-urls` keeps links to a garden's earlier addresses working after it moves to `--readable-urls`. Use it when the site was published before with lsg's default layout or with Logseq's own publishing:
		- ```sh
		  lsg publish --graph /path/to/garden --output /tmp/new-site --filename-format triple-lowbar --include GitP --readable-urls --redirect-old-urls
		  ```
		- | Old address | Opens |
		  | --- | --- |
		  | `p-<digest>.html#ls-block-1`, from lsg's default layout | The page's folder, such as `GitP/A/Session/#ls-block-1` |
		  | `#/page/gitp%2Fa%2Fsession`, from Logseq's published site | The page named by the title, journal title or alias, ignoring letter case |
		  | `#/all-pages` | All pages |
		  | `#/graph` | `graph.html` |
		- A page that lsg titles in the spelling of its own alias, such as `pages/Solvespace.md` with `alias:: [[SolveSpace]]`, also gets a redirect at the digest file of `Solvespace`, the title that earlier releases used.
		- Each digest redirect is a small file at the output root. It works with JavaScript turned off, without the `#fragment`, and asks search engines to index the page's folder instead.
		- `index.html` fetches `lsg-old-urls.json`, a map of page names to URLs, only when its address starts with `#/page/`. An alias that names two pages is left out. A name that matches no page leaves the reader on `index.html`. Chrome and Firefox block that fetch for a site opened from disk, so `#/page/` links work only when a server serves the site.
		- Without `--readable-urls`, pages are already at their digest files, so only the `#/` links are redirected.
		- A digest redirect whose name another generated file already has, such as a page titled `p-<digest>.html`, stops the build before it creates the output directory and names the page.
		- Rust callers set `SiteOptions::old_url_redirects` to `true`.
	- ### Redirects from renamed pages
		- When you rename a page, keep its old name as an alias, and links to the old address keep working:
		- ```markdown
		  alias:: [[lsg/How To/Edit a Garden in Neovim]]
		  ```
		- With `--readable-urls` and `--redirect-old-urls`, `lsg publish` writes a redirect at the address of each alias that names one page, such as `lsg/How%20To/Edit%20a%20Garden%20in%20Neovim/`. The redirect opens the page and keeps the `#fragment`, as a link to the alias does in Logseq.
		- An alias gets no redirect, and no error, when it names two pages, when a page the build publishes already has its address, ignoring letter case, or when `:lsg/redirects` below lists the same address. An alias of a page that `public:: false` withholds gets none either.
		- When you would rather not keep the old name as an alias, list it in the garden's `logseq/config.edn` under `:lsg/redirects` instead. The key maps each old page name to the current title, both strings:
		- ```clojure
		  :lsg/redirects {"lsg/How To/Install with mise" "lsg/How-To/Install-with-mise"}
		  ```
		- With `--readable-urls` and `--redirect-old-urls`, `lsg publish` writes a redirect at each old name's address, such as `lsg/How%20To/Install%20with%20mise/`. Opening `lsg/How%20To/Install%20with%20mise/#ls-block-1` takes the browser to `lsg/How-To/Install-with-mise/#ls-block-1`. A Logseq link such as `#/page/lsg%2FHow%20To%2FInstall%20with%20mise` opens the current page too. `lsg publish` writes these redirects only when both options are given. Logseq ignores the key.
		- The current title can be any page, journal or namespace page the build publishes, in any letter case.
		- These problems stop the build before it creates the output directory, and the error names `logseq/config.edn`, the key and the entry:
			- the value is not a map of strings to strings, or lists an old name twice;
			- the current title is not a page the build publishes, which also rules out an entry that points at another old name;
			- the old name is still a published page, or has the same address as one, ignoring letter case;
			- two old names have the same address, ignoring letter case;
			- the old name cannot have a readable address, or its address would fall inside a file or folder the build writes at the output root.
		- `lsg publish` stops on a malformed value with or without `--redirect-old-urls`, and checks the other problems in this list only when it writes the redirects.
