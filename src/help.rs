use serde::Serialize;
use serde_json::json;

use crate::cli::{Format, HelpArgs, HelpOperation};
use crate::docs;

#[derive(Serialize)]
struct Section {
    level: u8,
    title: &'static str,
    section: &'static str,
    content: String,
}

fn document(path: &[&str], programmatic: bool) -> Vec<Section> {
    let version = path == ["version"];
    let publish = path == ["publish"];
    let lookup = path == ["lookup"];
    let lsp = path == ["lsp"];
    let command = if version {
        "lsg version"
    } else if publish {
        "lsg publish"
    } else if lookup {
        "lsg lookup"
    } else if lsp {
        "lsg lsp"
    } else {
        "lsg"
    };
    let mut sections = vec![
        Section { level: 1, title: "Purpose", section: "purpose", content: if lookup {
            "Print the source file of a Logseq page named by its title, an alias or a journal date, for opening in an editor or reading by an agent.".into()
        } else if lsp {
            "Serve the Language Server Protocol (LSP) for a Logseq garden over standard input and output, so an editor such as Neovim can ask where a page link, tag, block reference or property leads.".into()
        } else if publish {
            "Generate local HTML pages and referenced assets from selected Logseq namespaces through the shared Rust SDK.".into()
        } else if version {
            "Report the installed Logseq Gardener version. Use this when reporting a bug or identifying a build.".into()
        } else {
            "Logseq Gardener provides a terminal interface for people and coding agents working with Logseq Markdown gardens. Use lookup to find a page's source file, lsp to serve an editor, publish to generate selected local HTML pages, or version to identify the installed build.".into()
        }},
        Section { level: 2, title: "Usage", section: "usage", content: format!(
            "Usage: {command}{}\n       {command} help [outline | section <section> [--recursive]]\n       {command} --help\n\nOptions:\n  -h, --help          Show this documentation\n  -V, --version       Report the installed version\n  --format human|json Select output format (default: human)\n  --programmatic     Add guidance for scripts and agents\n  --no-input         Explicit noninteractive mode (the default)\n\nOutline options: --level N or --max-level N (1 through 6).\nSection option: --recursive includes descendant sections.",
            if lookup { " NAME --graph PATH --filename-format legacy|triple-lowbar" } else if publish { " --graph PATH --output PATH --filename-format legacy|triple-lowbar [--include NAMESPACE]... [--include-all] [--exclude NAMESPACE]... [--stylesheet PATH] [--homepage TITLE] [--search] [--journals] [--readable-urls] [--redirect-old-urls] [--plugin PATH]... [--timings]" } else if version { " [--format human|json]" } else if lsp { "" } else { " [lookup | lsp | publish | version]" }
        )},
        Section { level: 2, title: "Commands", section: "commands", content: if version || publish || lookup || lsp {
            "No child commands. Use help to read this document, help outline to list headings, or help section <section> to retrieve a heading.".into()
        } else {
            "lookup   Print the source file of a named page.\nlsp      Serve an editor over the Language Server Protocol.\npublish  Generate selected local HTML pages.\nversion  Report the installed version.\n\nUse lsg lookup help, lsg lsp help, lsg publish help or lsg version help for each command's documentation. Use lsg help outline to discover headings and lsg help section <section> to read a section.".into()
        }},
        Section { level: 2, title: "Behavior", section: "behavior", content: "Help displays documentation included in lsg; version reports the installed build. Both work offline and finish without prompts, a pager, or reading standard input. They leave garden files unchanged.".into() },
        Section { level: 3, title: "Permissions", section: "permissions", content: "You only need permission to run lsg.".into() },
        Section { level: 2, title: "Examples", section: "examples", content: if lookup {
            "nvim \"$(lsg lookup nvim --graph ~/garden --filename-format triple-lowbar)\"\n\nOpens the page titled or aliased nvim in Neovim; the command prints its path, such as ~/garden/pages/nvim.md. With --format json the result also gives the title, the path relative to the garden, page or journal, and whether the name matched the title, an alias or a journal date.".into()
        } else if lsp {
            format!("vim.lsp.config(\"logseq_gardener\", {{ cmd = {{ \"lsg\", \"lsp\" }}, filetypes = {{ \"markdown\" }}, root_markers = {{ \"logseq\" }} }})\nvim.lsp.enable(\"logseq_gardener\")\n\nThese two lines of Neovim 0.11 Lua start lsg lsp for a Markdown buffer inside a folder that holds a logseq folder. {} gives a configuration that checks for logseq/config.edn, a LazyVim variant and a way to check that the server attached.", docs::page_link("lsg/How To/Edit a Garden in Neovim"))
        } else if publish {
            "lsg publish --graph /path/to/garden --output /tmp/new-site --filename-format triple-lowbar --include My/AI --exclude My/AI/Agent\n\nPublishes My/AI and descendants, except My/AI/Agent and descendants. Open /tmp/new-site/index.html. Choose a fresh output directory with an existing parent outside the garden.".into()
        } else if version {
            "lsg version --format json\n\nReturns the program name and installed version in one JSON document, for use in a bug report or script.".into()
        } else {
            "lsg help outline\n\nLists the available documentation headings. Copy a section identifier into:\n\nlsg help section behavior --recursive\n\nPrints command behavior and its permissions section. To identify your installation, run lsg version.".into()
        }},
        Section { level: 2, title: "Output and exits", section: "output", content: "Results go to stdout and diagnostics go to stderr. JSON responses include format_version 1 and command_path. Invalid commands leave stdout empty. Exit 0 means success (including a closed downstream pipe), 2 means invalid arguments or an unknown section, and 1 means output could not be written. Redirected output contains no terminal control sequences.".into() },
    ];
    if path.is_empty() {
        sections.iter_mut().find(|s| s.section == "behavior").unwrap().content = "Help and version work offline without prompts, a pager, or reading stdin. Lookup reads a garden and prints a page's source path. Lsp reads a garden and answers an editor's requests on stdin and stdout until the editor ends the session. Publish reads a garden and creates a fresh HTML directory outside it, leaving source files unchanged; use lsg publish help for selectors, destination protection and rendering limitations.".into();
        sections.iter_mut().find(|s| s.section == "permissions").unwrap().content = "Help and version only require permission to run lsg. Lookup and lsp require read access to the garden. Publishing requires read access to the garden, referenced assets and any selected stylesheet, plus write access to the destination parent.".into();
    }
    if publish {
        sections
            .iter_mut()
            .find(|s| s.section == "behavior")
            .unwrap()
            .content = format!(
            "Reads the garden and writes a new directory outside it; source files stay unchanged. Selection is case-sensitive, matches roots and slash-separated descendants, and exclusions win. Repeat --include and --exclude; an empty include list selects nothing. --include-all selects every page, less --exclude roots; --include roots beside it are checked and change nothing. Within the selection, pages and journals marked public:: false are withheld, and, unless logseq/config.edn sets :publishing/all-pages-public? true (or :all-pages-public? true), so is every page and journal not marked public:: true; a garden without logseq/config.edn publishes every page not marked public:: false. Each namespace segment must be nonempty with no surrounding whitespace or controls. --graph, --output and --filename-format are required for publishing. Use triple-lowbar for :file/name-format :triple-lowbar in logseq/config.edn, otherwise legacy. Optional --stylesheet PATH copies a readable regular .css file to custom.css and loads it after built-in styles on every page. Symlink components are refused; CSS resource URLs resolve from the output root and only the stylesheet itself is copied. Stylesheet input is checked before output creation. Optional --homepage TITLE selects one visible page title or alias for index.html and moves the page list to pages.html; missing or ambiguous homepages fail before output creation. Optional --journals publishes journals as pages titled with :journal/page-title-format, under the same public rules, and, unless :feature/enable-journals? is false, writes a journals feed: the three newest journals dated on or before the build date (UTC, from SOURCE_DATE_EPOCH when set) at index.html, or journals.html with --homepage, then seven per journals-N.html file; the page list then moves to pages.html. Optional --search emits a versioned external search manifest, corpus and pure evaluator; generated pages advertise the manifest without loading search data. See {search_data} for the data contract and host integration. Optional --readable-urls writes each page, journal and namespace page to a folder named by its title, such as GitP/A/Session/index.html, and links to it as GitP/A/Session/, percent-encoding every character of a segment other than letters, digits and - . _ ~; index.html, pages.html, the journals feed and graph.html stay at the output root, and links work from disk and under any server path. Each page, journal and namespace page names its own address in a <link rel=\"canonical\">, relative to the site root, and a --homepage page names the site root. With --readable-urls, a title with an empty, . or .. segment, whitespace at either end of a segment, a backslash or a control character keeps its p-<digest>.html file and gets a diagnostic; a folder that titles spell in different letter case gets one spelling, the title of the page it holds or else the first in sort order; titles whose paths differ only in letter case, and a title whose first segment is a file or folder the build writes at the root, fail before output creation, naming the pages; see the Readable URLs section of {publish_options}. Optional --redirect-old-urls keeps old links working: index.html opens the page that a Logseq #/page/NAME link names by title, journal title or an alias of one page, ignoring letter case, and #/all-pages and #/graph open All pages and graph.html; with --readable-urls, each page also gets a file at its old p-<digest>.html name that opens its folder and keeps the #fragment. A redirect file that another generated file would replace fails before output creation; see the Old URL redirects section of {publish_options}. Every build writes lsg-site.json, a versioned list of published pages and copied assets for build tools. Optional --plugin PATH adds a site plugin; see the plugins section. Optional --timings also reports how long each publication phase took; it changes no published file. Existing output is refused. A write failure may leave partial new output; retry with a fresh destination after fixing the error. Works offline with no prompts or stdin.",
            search_data = docs::page_link("lsg/Ref/Static Search Data"),
            publish_options = docs::page_link("lsg/Ref/Publish Options")
        );
        sections.iter_mut().find(|s| s.section == "permissions").unwrap().content = "Requires read access to the source garden and referenced assets, and write access to the existing parent of the new output directory.".into();
        sections.push(Section { level: 2, title: "Plugins", section: "plugins", content: format!("Repeat --plugin PATH to add site plugins. Each PATH is a JSON manifest with id (lower-case letters, digits and hyphens), apiVersion 1, version, module (an ES module path relative to the manifest), optional styles (CSS paths relative to the manifest), activation (after-load or on-demand), optional pageProperties (page properties the plugin may read; only values the page shows readers reach it) and optional build. build is an object with command (a list: the program and its arguments, run once per build in the manifest's folder without a shell), optional blocks (true to receive every block, default false) and optional timeoutSeconds (1 to 600, default 60); with build, module and activation may be left out. The command reads the published pages as one JSON document on stdin and writes rows and page metadata as one JSON document on stdout. Every manifest is checked before output creation: an unsupported apiVersion, a malformed or repeated id, a missing or unknown field, a manifest with neither module nor build, or a module, stylesheet or build program path that is absolute, contains .., passes through a symlink or is not a regular file fails with exit 1 and no output. A build command that cannot start, exits non-zero, times out or returns a rejected contribution also fails with exit 1 and no output. The module and stylesheets are copied to plugins/<id>/. With a plugin module, every page carries its plugin metadata and loads a small host module after first paint; the host keeps plugin regions in place while readers move between pages. Plugins are trusted code: modules run in the reader's browser and build commands run with your file access. See {host_api} for the host API and the lifecycle, and {build_protocol} for the build protocol.", host_api = docs::page_link("lsg/Ref/Plugin Host API"), build_protocol = docs::page_link("lsg/Ref/Build Plugin Protocol")) });
        let shipped: Vec<String> = logseq_gardener_sdk::first_party::FirstParty::ALL
            .iter()
            .map(|plugin| format!(":{} {}", plugin.id(), plugin.summary()))
            .collect();
        sections.push(Section { level: 2, title: "First-party plugins", section: "first-party-plugins", content: format!("lsg ships plugins that a garden turns on in its own logseq/config.edn with one top-level key, for example :lsg/plugins [:podcast-episode :sequence-header]; there is no command-line flag. Logseq ignores the key. Each entry is a keyword naming a plugin this lsg ships: {}. A turned-on plugin's module and stylesheet are written to plugins/<id>/, listed in lsg-site.json with the lsg version, and load only on pages it applies to; it shares one id namespace with --plugin manifests. A value that is not a vector, an entry that is not a keyword, an unknown or repeated name, or a --plugin manifest with the id of a turned-on plugin fails with exit 1, empty stdout, a message naming logseq/config.edn and the entry, and no output. An absent key or :lsg/plugins [] builds the same site as before. See {}.", shipped.join("; "), docs::page_link("lsg/Ref/First-Party Plugins")) });
        sections.push(Section { level: 2, title: "Installable sites", section: "installable-sites", content: format!("A garden lets readers install its site as an app with one top-level key in its own logseq/config.edn, for example :lsg/install {{:name \"Ghost in the Patch\" :short-name \"GitP\" :icon \"assets/app-icon.png\"}}; there is no command-line flag. Logseq ignores the key. :name is 1 to 45 characters; :short-name is 1 to 12 characters and is required when :name is longer than 12; :icon is a PNG inside the garden folder, square, 512 to 1024 pixels on a side and at most 256 KB, and lsg copies it unchanged. The site then holds lsg.webmanifest, lsg-icon.png and lsg-install.js at its root, and every full page links the manifest and the icon, sets theme-color for light and dark and adds a hidden Install app item to the More menu that Chromium browsers show. All links are relative, so the site installs under a GitHub Pages path and with --readable-urls. Installation adds no service worker, cache or browser storage. A missing or unknown key, a value of the wrong type, a name out of range or an icon that fails a check fails with exit 1, empty stdout, a message naming logseq/config.edn, the key and the problem, and no output. An absent key builds the same site as before. See {}.", docs::page_link("lsg/Ref/Install Options")) });
        sections.push(Section { level: 2, title: "Favicons", section: "favicons", content: format!("A garden names the browser-tab icons of its site with one top-level key in its own logseq/config.edn, for example :lsg/favicon {{:svg \"assets/favicon.svg\" :png \"assets/favicon-32.png\" :ico \"assets/favicon.ico\" :apple-touch-icon \"assets/apple-touch-icon.png\"}}; there is no command-line flag. Logseq ignores the key. Each entry is optional and the map needs at least one. Each path is inside the garden folder and each file is at most 100 KB: :ico is an ICO file, :png a square PNG, :apple-touch-icon a square PNG of 120 to 1024 pixels and :svg an SVG file. lsg copies them unchanged to favicon.ico, lsg-favicon.png, lsg-favicon.svg and lsg-apple-touch-icon.png at the site root, and every full page links them in that order with relative URLs, so they work under a GitHub Pages path and with --readable-urls. With :lsg/install, an :apple-touch-icon entry replaces the app icon's apple-touch-icon link; the manifest keeps the app icon. An unknown entry, a value of the wrong type or a file that fails a check fails with exit 1, empty stdout, a message naming logseq/config.edn, the key and the problem, and no output. An absent key builds the same site as before. See {}.", docs::page_link("lsg/Ref/Favicon Options")) });
        sections.push(Section { level: 2, title: "Offline reading", section: "offline-reading", content: format!("A garden offers readers offline copies of the pages they open with one top-level key in its own logseq/config.edn, :lsg/offline true; there is no command-line flag. Logseq ignores the key. The site then holds lsg-sw.js and lsg-offline.js at its root, and every full page loads lsg-offline.js with defer and adds two hidden items to the More menu: Save pages for offline reading and Remove offline copies. Nothing is registered or stored until a reader chooses Save. The service worker keeps at most 250 responses and 32 MB per garden, at most 256 KB each, for 30 days, answers from the network first, and works only for a site served from a folder over HTTPS or localhost, never at the root of an origin. :lsg/offline false writes an lsg-sw.js that deletes readers' copies and unregisters itself; publish it before removing the key. Any other value fails with exit 1, empty stdout, a message naming logseq/config.edn, the key and the problem, and no output. An absent key builds the same site as before. See {}.", docs::page_link("lsg/Ref/Offline Options")) });
        sections.push(Section { level: 2, title: "Limitations", section: "limitations", content: format!("Any parsed public:: false property withholds the whole page; excessive nesting also withholds pages. Without --journals, journals are skipped and counted in skipped_journals; with it, a journal whose file name is not a date in the journal file-name format is skipped with a diagnostic. Unique selected titles and aliases resolve page links. Unique explicit outline UUID references link to selected targets. Supported HTTPS raster images and audio render directly; browsers load remote media when viewed. Selected visible page and block embeds expand with cycle, depth and total-expansion limits. Markdown page-filename links, unavailable embeds, unresolved references, queries, raw HTML and Hiccup receive visible fallbacks and local diagnostics. Only supported referenced assets beneath assets/ are copied; unsafe asset paths are refused. See {rendering} for supported types and rendering limits.", rendering = docs::page_link("lsg/Ref/Rendering and Assets")) });
    }
    if lsp {
        sections.iter_mut().find(|s| s.section == "behavior").unwrap().content = "An editor starts lsg lsp and exchanges LSP messages with it on stdin and stdout; run by hand it waits for a client. The garden root is the nearest folder, at or above the workspace folder or root URI the editor sends, that holds logseq/config.edn. The server reads :file/name-format, the journal formats, :hidden, :property/separated-by-commas, :property-pages/enabled? and :default-templates from that file, then every Markdown file beneath pages/ and journals/, skipping names that start with a dot, node_modules and :hidden entries, and reports progress while it reads. It keeps the pages in memory: the text of an open editor buffer takes the place of its file until the buffer closes, and a file that the Logseq app, git or another program changes is read again. A file created or deleted beneath assets/ updates the warnings on the links to it. A change to logseq/config.edn reads the whole garden again. Positions use UTF-8 when the editor offers it and UTF-16 otherwise. A page name in a property value is a [[link]] or #tag in any value, or one of the names separated by commas in an alias::, aliases:: or tags:: value or in the value of a key that :property/separated-by-commas lists, as Logseq reads them. Go to definition on a page link, tag, alias, journal date, block reference, embed or page name in a property value answers with the page's file or the block's line; a page or journal that has no file gets the path Logseq would create, pages/<file name>.md or journals/<date>.md. Go to definition on the date after SCHEDULED: < or DEADLINE: < answers with that day's journal in the same way, and on a property key with the page named after the key, as Logseq links it unless :property-pages/enabled? is false. Find references on any of those, that date included, lists every place that names the same page, including by an alias, or the same block, and on a journal also the date after each SCHEDULED: < or DEADLINE: < that names its day; on a {{query …}} it lists the first line of each block the simple query matches, where a block names each page name in its property values, or the start of each page's file for a query that returns pages, leaving out the query's own block and any block whose parent block also matches; on a #+BEGIN_QUERY block whose :query is in the simple query language it lists the same, and keeps a block whose parent block also matches when the map sets :remove-block-children? false; on one whose :query is Datalog over pages it lists the start of each page's file the query and its :result-transform leave, in place of a :view; on a {{namespace …}} it lists the start of the file of each page under the namespace; elsewhere in a page it lists the links to that page, and in a journal also those planning dates. Document highlights mark the places in the open page that find references would list there, with the page's own alias:: names and the id:: value of a referenced block marked as writes, and none in plain text. Semantic tokens mark each page link, page embed and page name in a property value as class, each tag as decorator, each block reference and block embed as macro, each property key as property, each SCHEDULED: or DEADLINE: date as number, each block's task marker, such as TODO, as keyword and the [#A], [#B] or [#C] priority after it as enumMember, so the editor's colour scheme colours them. On the first line of a DONE, CANCELED or CANCELLED block every token has the deprecated modifier, and the text between them is a comment with that modifier, so the editor strikes the line through as Logseq does. Each highlight, ^^text^^ or ==text==, is a string between the other tokens inside it. A macro's opening braces and name, such as {{query, and its closing braces are a function, and an embed's link keeps its own colour. A property line Logseq hides from the reader, such as id:: or collapsed:: true, or whose key logseq/config.edn lists in :block-hidden-properties, is one comment from its key to the end of its value, so the editor dims it, and the server asks the editor to fetch the tokens again when that setting or :property/separated-by-commas changes. The #+BEGIN_ and #+END_ of a block and the name after each, such as #+BEGIN_QUERY and #+END_QUERY, are a keyword, so the editor shows where a query, a callout or a code block opens and closes. Each line of a drawer, from :LOGBOOK: or another :NAME: line through :END:, is one comment, so the editor dims it as Logseq shows a drawer folded and faded. Hover shows a page's title, aliases, reference count and first lines, or a block's text below its page and parent blocks; on the date after SCHEDULED: < or DEADLINE: < it shows that day's journal; on a property key it shows the page named after the key; on a {{namespace …}} it shows the tree of pages under the namespace, as Logseq draws it, including pages that only links, tags and property values name. Document links cover each {{youtube-timestamp …}} that follows a YouTube {{video …}} or {{youtube …}} macro on its page, or an embed of a page or block that shows one, with that video's watch URL at the timestamp as the target, so the editor's key that opens a link, gx in Neovim, plays the video from that point as a click does in Logseq. Inlay hints show the first line of the referenced block after each block reference and block embed, and the server asks the editor to fetch the hints again when a referenced block changes in another file. Unless logseq/config.edn sets :feature/enable-timetracking? false, a TODO, LATER or DONE block whose :LOGBOOK: drawer holds finished CLOCK lines also gets a hint at the end of its first line with the time they add up to, such as 1h20m, as Logseq shows it beside the block. Rename on a page link, tag, alias or page name in a property value renames that page, and elsewhere in a page it renames the page itself: the answer is one workspace edit that rewrites every [[link]], #tag, embed and property value that names the page by its title, renames its namespace children with their links, and renames each page file as Logseq names it. Links written with an alias stay. A new name that is the title of another page merges the two pages as Logseq does: every reference gets that page's title, the renamed page's blocks go to the end of that page after its properties as one block, its file is deleted and its namespace children keep their names. After a merge asked for from the renamed page's own document, the server shows the page that received the blocks with window/showDocument once the editor has deleted the file. The server refuses a new name that is empty, belongs to another page as an alias or spells a journal date. Rename on a property key renames that key on every key:: line of the garden, in page properties and block properties, and leaves the values as written. Keys match as Logseq stores them, without regard to letter case and with _ counting as -, and the new key is written as typed. The server refuses a key with a built-in meaning in Logseq, such as id, title, alias, tags or collapsed, as the old or the new key, a new key that Logseq would not read as a property key, and a rename that would leave a block that writes both keys with two lines of one key. Completion offers page titles, aliases, namespace pages and journal titles after [[ and #, where today, tomorrow and yesterday offer the journal of that day by the local date, blocks after ((, including, once three characters are typed, blocks that write no id, which get a new id:: line where Logseq writes one, through the lsg.writeBlockId command when the block is in another file, property keys at the start of a property line, the values already written for a key after key::, the files beneath assets/ after ](../assets/ in a link or an image, and after SCHEDULED: < or DEADLINE: < on a line of its own the 14 days from today written as Logseq writes them, such as 2026-12-04 Fri, keeping a time and a repeater after the date, and after a < that starts the text of a line Logseq's block commands, such as query, src, quote and note, each writing its empty block, #+BEGIN_QUERY … #+END_QUERY or a code fence, at the line's indent with the cursor inside when the editor takes snippets, and after a / that starts the text of a line or follows white space Logseq's / commands that write text, such as /Page reference, /Underline, /Query, /Embed Video URL and /Today, /Tomorrow and /Yesterday, which link that day's journal, and /Current time, which writes the local time as HH:MM, and the / commands that change the block, /h1 to /h6, the task markers such as /TODO and /DONE, and /A, /B and /C, which remove the typed command and write the heading's # marks, the marker or the priority into the block's first line as Logseq does, a marker also writing or closing a CLOCK line in the block's :LOGBOOK: drawer as lsg.cycleTask does, by Logseq's rules for each change of marker, and /Scheduled and /Deadline, which remove the typed command and write SCHEDULED: or DEADLINE: with today's date after the block's first line, in place of the block's own line with that keyword, and /Number list, which removes the typed command and writes logseq.order-list-type:: number after the block's property lines, or removes that line when the block has it, and /Number children, which writes that line on each child block one level down, or removes it from each child when any child has it, and /Code block and /Calculator, which write an empty code fence or calc block on lines of their own at the block's indent, and after Underline one Template: item for each block in the garden that writes template::, such as Template: Weekly, which removes the typed command and copies the template block and its children as Logseq's /Template does: in place of a block that holds nothing else, as the first children of a block with children, and after the block otherwise, without the template block when it writes template-including-parent:: false, without the template::, template-including-parent:: and id:: lines, and with <% today %>, <% yesterday %>, <% tomorrow %>, <% time %> and <% current page %> replaced, at most 100 items for one request. Folding ranges give one fold per block that spans more than one line, from the bullet to the block's last child, one for page properties and one for each drawer, such as :LOGBOOK: … :END:; a block that writes collapsed:: true and a drawer get the kind region. Document symbols list the page's blocks as a tree, and workspace symbols find at most 100 pages and journals by title or alias. The lsg.openJournal command takes today, tomorrow, yesterday or a date, answers with the journal's file, or the file Logseq would create, and asks the editor to show it. When logseq/config.edn sets :default-templates {:journals \"name\"} and today's journal has no file or holds only white space, the command first sends an edit that writes that template's blocks into today's journal as Logseq does when it creates the journal, and its answer names the template. The lsg.blockReference command takes a document and a position and answers with ((id)) and {{embed ((id))}} for the block there; a block that writes no id gets a new id:: line where Logseq writes one. The lsg.cycleTask command takes a document and a position and moves the block there to its next task state as Logseq's Toggle TODO does: no marker, TODO, DOING, DONE, or LATER, NOW, DONE by :preferred-workflow. Unless logseq/config.edn sets :feature/enable-timetracking? false, it also writes the block's :LOGBOOK: drawer as Logseq does: a CLOCK line with the local time when the block moves to DOING or NOW, and the end time and duration on that line when it moves to DONE, without seconds when :logbook/settings sets :with-second-support? false. With a range in place of the position it moves every block that has a line in the range, each from its own marker, in one edit. The lsg.setPriority command takes a document, a position or a range, and the priority A, B or C, and writes [#A], [#B] or [#C] into the first line of each block after its task marker, in place of a priority written there, as Logseq's /A, /B and /C commands do; it leaves a block that has the priority already. A code action on a page link, tag, embed or page name in a property value whose page has no file offers to create the file Logseq would create, holding one empty bullet. A code action on a block with nested blocks offers to turn the block into a page: the nested blocks go to a new page named after the block's first line, and the block becomes a link to that page. When that page has a file, the action offers to add the nested blocks to the end of it. It writes no file itself; the editor applies the edit of a rename and of a code action. It offers no formatting. It answers two requests of its own: lsg/status returns the garden root, the settings in use and the number of pages and journals, and lsg/occurrence returns the link, tag, block reference or property at a position and the page or block it leads to. It publishes diagnostics for each open document and for each file that changes on disk: an error for a block reference or block embed whose id no block has, an error for an id:: value that more than one block writes, a warning for an embed of a page without a file, a warning for a link or an image to a file in assets/ that does not exist, and a warning for a SCHEDULED: or DEADLINE: date whose weekday names another day, which Logseq ignores; a code action of the kind quickfix on that weekday writes the date's own. A page link or tag to a page without a file gets no diagnostic, because linking a page is how Logseq creates it. Works offline with no prompts.".into();
        sections
            .iter_mut()
            .find(|s| s.section == "permissions")
            .unwrap()
            .content = "Requires read access to the garden.".into();
        sections.iter_mut().find(|s| s.section == "output").unwrap().content = "Stdout carries only LSP messages, each a JSON-RPC document after a Content-Length header; --format changes nothing there. Help goes to stdout as for every command. Exit 0 means the editor sent shutdown and then exit. Exit 1 means the session ended another way, with the reason on stderr: the editor closed the connection without shutdown, or no folder at or above the editor's folder holds logseq/config.edn, in which case the editor also receives the reason as the error of its initialize request. Exit 2 means invalid arguments or an unknown section.".into();
        sections.push(Section { level: 2, title: "Limitations", section: "limitations", content: "Renaming a property key changes key:: lines only: a query, a query-properties:: value or a setting in logseq/config.edn that names the key keeps the old name, and so do keys written in front matter. A page rename leaves a property key of the same name as written. A rename that gives a file a new name needs an editor that advertises the rename resource operation, and a rename that merges the two pages needs the delete resource operation, as Neovim advertises both. A merge leaves the renamed page's alias:: line on a block, where it names no page, and a journal takes no part in a merge. Markdown files outside pages/ and journals/ are left out. A pages/ or journals/ folder created after the server starts is read when the editor restarts the server.".into() });
    }
    if lookup {
        sections.iter_mut().find(|s| s.section == "behavior").unwrap().content = "Reads logseq/config.edn and every Markdown file Logseq reads: pages/, journals/ and the garden's other visible folders, less :hidden entries and, outside pages/ and journals/, files git ignores. It then prints the absolute or relative path, as --graph spells it, of each page the name reaches; files stay unchanged. NAME matches a page title (from the file name or a leading title:: property), a leading alias:: name, or a journal's date in its title format, yyyy-MM-dd, yyyy_MM_dd or MMM do, yyyy. Matching ignores case and surrounding spaces. Every page counts, including pages marked public:: false. --graph and --filename-format are required; use triple-lowbar for :file/name-format :triple-lowbar in logseq/config.edn, otherwise legacy. When NAME starts with a dash or is the word help, put the options first and -- just before NAME. Works offline with no prompts or stdin.".into();
        sections
            .iter_mut()
            .find(|s| s.section == "permissions")
            .unwrap()
            .content = "Requires read access to the garden.".into();
        sections.iter_mut().find(|s| s.section == "output").unwrap().content = "Prints one path per line on stdout. When several pages share the name, all of them print in source-path order and stderr says how many matched. JSON reports format_version 1, command_path [lookup], query, diagnostic_count and pages, each with title, path, relative_path, kind (page or journal) and matched_by (title, alias or journal-date). Files left out because their title or journal date cannot be read are listed on stderr. Exit 0 means at least one page matched, 1 means no page matched or the garden could not be read (stdout empty), and 2 means invalid arguments or an unknown section. A closed downstream pipe exits 0. Redirected output contains no terminal control sequences.".into();
        sections.push(Section { level: 2, title: "Limitations", section: "limitations", content: "Each call reads and parses the whole garden; on a garden of about 9,000 pages that takes under a second. Names are not matched by prefix or fuzzily. Namespace pages that exist only through child pages have no file and are not found.".into() });
    } else if !version && !lsp {
        sections.iter_mut().find(|s| s.section == "output").unwrap().content = "Results go to stdout and diagnostics go to stderr. JSON responses include format_version 1 and command_path. Publish reports pages, journals, assets, withheld_pages, skipped_journals, diagnostic_count, output_directory and index_path (paths are display strings). With --timings, publish also reports how long each phase took: one stderr line in milliseconds, or timings (a list of phase and ms) and total_ms in JSON. Unsupported content with a completed site exits 0. Fatal generation failures leave stdout empty and exit 1. Exit 2 means invalid arguments or an unknown section. Output write failure exits 1; a closed downstream pipe exits 0. Redirected output contains no terminal control sequences.".into();
    }
    if path.is_empty() {
        sections
            .iter_mut()
            .find(|s| s.section == "output")
            .unwrap()
            .content += " A lookup that matches no page also exits 1 with empty stdout; lsg lookup help lists its JSON fields. Lsp writes only Language Server Protocol messages to stdout; lsg lsp help lists its exits.";
    }
    if programmatic {
        sections.push(Section { level: 2, title: "Programmatic use", section: "programmatic", content: format!(
            "Pipe or redirect stdout directly; no interactive display or pager is used. Use {command} help --format json for immediate child_commands. Request each child's help to discover the hierarchy offline. Use {command} help outline --format json and {command} help section behavior --format json to retrieve sections. --recursive includes descendants. All JSON documents carry format_version 1. Stdin may be closed; --no-input is accepted explicitly. Check the exit code and keep stderr separate from JSON stdout."
        ) });
    }
    sections
}

pub fn render(
    path: &[&str],
    args: &HelpArgs,
    format: Format,
    programmatic: bool,
) -> Result<String, String> {
    let sections = document(path, programmatic);
    let selected: Vec<&Section> = match &args.operation {
        None => sections.iter().collect(),
        Some(HelpOperation::Outline { level, max_level }) => sections
            .iter()
            .filter(|s| {
                level.is_none_or(|l| s.level == l) && max_level.is_none_or(|l| s.level <= l)
            })
            .collect(),
        Some(HelpOperation::Section { section, recursive }) => {
            let mut selected = Vec::new();
            for (index, s) in sections.iter().enumerate() {
                if s.section == section {
                    selected.push(s);
                    if *recursive {
                        selected.extend(
                            sections[index + 1..]
                                .iter()
                                .take_while(|child| child.level > s.level),
                        );
                    }
                }
            }
            if selected.is_empty() {
                return Err(format!(
                    "unknown section {section:?}; use '{} help outline'",
                    format!("lsg {}", path.join(" ")).trim_end()
                ));
            }
            selected
        }
    };
    Ok(match format {
        Format::Human => selected
            .iter()
            .map(|s| {
                if matches!(args.operation, Some(HelpOperation::Outline { .. })) {
                    format!(
                        "{} {} ({})\n",
                        "#".repeat(usize::from(s.level)),
                        s.title,
                        s.section
                    )
                } else {
                    format!(
                        "{} {}\n\n{}\n\n",
                        "#".repeat(usize::from(s.level)),
                        s.title,
                        s.content
                    )
                }
            })
            .collect(),
        Format::Json => {
            let children = if path.is_empty() {
                vec![
                    json!({"name": "lookup"}),
                    json!({"name": "lsp"}),
                    json!({"name": "publish"}),
                    json!({"name": "version"}),
                ]
            } else {
                vec![]
            };
            let mut value = json!({"format_version": 1, "command_path": path, "programmatic": programmatic, "child_commands": children});
            if matches!(args.operation, Some(HelpOperation::Outline { .. })) {
                value["headings"] = json!(
                    selected
                        .iter()
                        .map(|s| json!({"level": s.level, "title": s.title, "section": s.section}))
                        .collect::<Vec<_>>()
                );
            } else {
                value["sections"] = json!(selected);
            }
            crate::output::json_document(&value)
        }
    })
}
