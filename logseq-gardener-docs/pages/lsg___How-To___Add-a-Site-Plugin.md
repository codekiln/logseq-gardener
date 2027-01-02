tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Ref/Plugin-Host-API]], [[lsg/Ref/Build-Plugin-Protocol]], [[lsg/Ref/First-Party-Plugins]], [[lsg/Static-Publishing]]

- # How To Add a Site Plugin to a Site Published with the [[lsg/CLI]]
	- ## Overview
		- A site plugin adds browser behaviour to a published site, such as a recording player that keeps playing while the reader moves between pages. A build plugin adds content to pages while `lsg` builds the site, such as a list of episodes under a heading of the homepage, or the chapter data an episode player reads; it replaces editing the generated HTML after the build. One plugin can do both.
		- Each plugin is a folder with a JSON manifest, which you pass to `lsg publish` with `--plugin`.
		- `lsg` also ships plugins, such as a podcast episode player, that a garden turns on in its `logseq/config.edn` without writing any code; see [[lsg/Ref/First-Party-Plugins]].
	- ## Prerequisites
		- A garden you can publish, as [[lsg/How-To/Publish-Selected-Namespaces]] shows.
		- Trust in the plugin's code. A browser module runs in the reader's browser with the page's full access, and a build command runs on your machine with your file access. [[lsg/Static-Publishing]] explains how far `lsg` limits what plugins receive.
		- For a build plugin, the program its command runs, such as Node.js for `node build.mjs`.
	- ## Main Steps
		- ### 1. Write the browser module
			- If the plugin changes pages in the browser, write an ES module whose default export has the plugin's `id`, `apiVersion: 1` and a `setup(host)` function. This module keeps one audio player across pages and loads into it the recording a page names in its `recording::` property:
			- ```javascript
			  export default {
			    id: 'episode-player',
			    apiVersion: 1,
			    setup(host) {
			      const region = host.persistentRegion('player');
			      const audio = host.document.createElement('audio');
			      audio.controls = true;
			      region.element.append(audio);
			      return host.onPageAdopted(({ metadata }) => {
			        if (metadata.recording && audio.dataset.recording !== metadata.recording) {
			          audio.dataset.recording = metadata.recording;
			          audio.src = metadata.recording;
			        }
			      });
			    },
			  };
			  ```
			- `host.persistentRegion` gives the plugin an element outside `<main>` that stays across navigations, and `host.onPageAdopted` calls its listener for the current page and after every navigation. [[lsg/Ref/Plugin-Host-API]] lists every member of `host` and what the listener receives.
			- If the module gets no `metadata` for a property, check that the page shows that property to readers: page properties must be turned on with `:publishing/page-properties?`, and the key must not be in `:block-hidden-properties`.
		- ### 2. Write the manifest
			- Save the manifest beside the module, for example as `lsg-plugin.json`:
			- ```json
			  {
			    "id": "episode-player",
			    "apiVersion": 1,
			    "version": "1.0.0",
			    "module": "player.mjs",
			    "styles": ["player.css"],
			    "activation": "after-load",
			    "pageProperties": ["recording"]
			  }
			  ```
			- `styles` lists stylesheets in the manifest's folder, such as a `player.css` for the player. Leave it out when the plugin has none.
			- `pageProperties` names the page properties the module reads. A page passes the values it shows readers to the module as `metadata`.
			- `activation` is `after-load` to import the module on every page, or `on-demand` to import it on the first page whose metadata has an entry for the plugin.
			- [[lsg/Ref/Plugin-Host-API]] describes every field and the checks the build makes.
			- If the build stops before it creates the output directory and names a manifest, fix the field it names. The build refuses a missing, unknown or malformed field, an unsupported `apiVersion`, a repeated `id`, a manifest with neither `module` nor `build`, and a module, stylesheet or program path that is absolute, contains `..`, passes through a symlink or is not a regular file.
		- ### 3. Publish with the plugin
			- Pass the manifest's path with `--plugin`. Repeat the option to add more plugins:
			- ```sh
			  lsg publish --graph /path/to/garden --output /private/tmp/plugin-site --filename-format triple-lowbar --include GitP --plugin plugins/episode-player/lsg-plugin.json --plugin plugins/episode-list/lsg-plugin.json
			  ```
			- The build copies each module and stylesheet to `plugins/<id>/` in the site and lists each plugin with a module in `lsg-site.json`.
		- ### 4. Check the site
			- Serve the site and move between pages. The plugin's persistent region stays in place while `<main>` changes.
			- Open the browser console to see errors from the module. A module that fails to import or throws in `setup` is logged and skipped, and the page and the other plugins keep working.
			- If clicks between pages reload the whole page, check that the page has page metadata; a fetch failure, or a page without metadata such as the graph view, loads normally.
	- ## Optional Steps
		- ### Add a build command
		  collapsed:: true
			- If the plugin adds content at build time, add a `build` section to the manifest. A plugin that only builds content may leave out `module` and `activation`:
			- ```json
			  {
			    "id": "episode-list",
			    "apiVersion": 1,
			    "version": "1.0.0",
			    "pageProperties": ["recording"],
			    "build": {"command": ["node", "build.mjs"], "blocks": false, "timeoutSeconds": 60}
			  }
			  ```
			- The program reads a JSON view of the published pages on standard input and writes a JSON document of contributions on standard output: rows of links and text to add under a block, and metadata values for the browser module. Set `"blocks": true` if it needs every block of every page. [[lsg/Ref/Build-Plugin-Protocol]] describes the view, the contributions and the rules they follow.
			- If the build stops and names a plugin, its program failed to start, exited non-zero, ran past `timeoutSeconds`, wrote something other than one contributions document, or returned a contribution the build rejected. The program's standard error appears in `lsg`'s.
		- ### Edit a block where an edit can land
		  collapsed:: true
			- In the live web view, which [[lsg/How-To/See-a-Page-Live-in-a-Browser]] shows, a plugin can read a block's text from the Neovim buffer with `host.text`, change it with `host.edit`, and add or remove blocks with `host.insert` and `host.remove`. A published site has none of these, so offer an edit only when the member exists.
			- This module adds a Done button to each block that starts with `TODO`. The button reads the block's text, changes `TODO` to `DONE` and writes the text back, so the block's links, references and properties stay as you wrote them:
			- ```javascript
			  export default {
			    id: 'todo-done',
			    apiVersion: 1,
			    setup(host) {
			      if (!host.edit) return;
			      const add = (item, signal) => {
			        if (!/^TODO\s/.test(item.textContent.trim())) return;
			        const button = host.document.createElement('button');
			        button.textContent = 'Done';
			        button.addEventListener('click', async () => {
			          const read = await host.text(host.block(item));
			          if (!read.found) return console.warn('todo-done:', read.reason);
			          const content = read.content.replace(/^TODO /, 'DONE ');
			          const result = await host.edit({ block: read.block, content });
			          if (!result.landed) console.warn('todo-done:', result.reason);
			        }, { signal });
			        item.append(button);
			      };
			      host.onPageChanged(({ blocks }) => {
			        for (const { element, signal } of blocks) if (element) add(element, signal);
			      });
			      return host.onPageAdopted(({ main, signal }) => {
			        for (const item of main.querySelectorAll('li[data-lsg-line]')) add(item, signal);
			      });
			    },
			  };
			  ```
			- `host.text` returns `content`, the block's text with its property lines and without its children, and `block`, the name to pass to `host.edit`. If you type in that block after the read, the edit settles as `stale` instead of overwriting what you typed. Typing elsewhere on the page leaves the name good.
			- Save the module as `plugins/todo-done/todo-done.mjs` in the garden, with a manifest beside it as step 2 shows, without `pageProperties`. Then list the manifest in the garden's `logseq/config.edn`, so the live view loads it:
			- ```clojure
			  :lsg/live-plugins ["plugins/todo-done/lsg-plugin.json"]
			  ```
			- The path is relative to the garden's folder and must stay inside it. The live view runs no build step, so leave `build` out of this manifest. `lsg publish` and `lsg preview` ignore the key.
			- **Review a garden's plugins before you open its live view.** A listed module runs in your browser with the page's full access and can change the buffer of the page it shows. In a garden someone else wrote, read each manifest `:lsg/live-plugins` lists and the module it names first.
			- Run `:Lsg live` on a page with a block such as `TODO buy pears`, and click Done: the block in Neovim becomes `DONE buy pears`, unsaved. If the browser shows `cannot prepare the garden:`, fix the entry or manifest it names and save `config.edn`. After you change the module, save a page or `config.edn` so the live view loads it again.
			- The button belongs to the block's content: a block that changes comes back in a change event with a new element and a new `signal`, so it gets one new button. Listening with `onPageChanged` also lets the host update only the blocks that changed, as long as every other plugin on the page listens for changes too.
			- When `found` or `landed` is `false` with `stale`, someone changed the block after the plugin read its name. Read the block's new name with `host.block` and try again.
			- A plugin can also add and remove blocks, with `host.insert` and `host.remove`. This module adds a Step button to each block that starts with `Steps:`, which adds a `TODO` child under it, and a Remove button to each block that starts with `DONE`. The module reads each block's text with `host.text`, because the page shows a `DONE` task as a checked box without the word:
			- ```javascript
			  export default {
			    id: 'steps',
			    apiVersion: 1,
			    setup(host) {
			      if (!host.insert) return;
			      const button = (item, label, signal, action) => {
			        const element = host.document.createElement('button');
			        element.textContent = label;
			        element.addEventListener('click', async () => {
			          const result = await action(host.block(item));
			          if (!result.landed) console.warn('steps:', result.reason);
			        }, { signal });
			        item.append(element);
			      };
			      const add = async (item, signal) => {
			        const read = await host.text(host.block(item));
			        if (!read.found || signal.aborted) return;
			        if (read.content.startsWith('Steps:')) {
			          button(item, 'Step', signal, (block) => host.insert({ block, content: 'TODO next step' }));
			        } else if (/^DONE\s/.test(read.content)) {
			          button(item, 'Remove', signal, (block) => host.remove({ block }));
			        }
			      };
			      host.onPageChanged(({ blocks }) => {
			        for (const { element, signal } of blocks) if (element) add(element, signal);
			      });
			      return host.onPageAdopted(({ main, signal }) => {
			        for (const item of main.querySelectorAll('li[data-lsg-line]')) add(item, signal);
			      });
			    },
			  };
			  ```
			- With no options, `host.insert` adds the new block as the last child, as Logseq's `insertBlock` does. Pass `sibling: true` to add it after the block instead, and `before: true` as well to add it right before the block; `before: true` alone makes it the first child. `host.remove` takes the block's children with it.
			- `host.registerSlashCommand` adds a command to the block editor's `/` menu. When you pick the command, the editor saves the block without the typed `/` text and closes, and your callback receives the block's name. This command adds a `TODO` child under the block:
			- ```js
			  export default {
			    id: 'steps',
			    apiVersion: 1,
			    setup(host) {
			      host.registerSlashCommand?.('Add a step', ({ block }) =>
			        host.insert({ block, content: 'TODO next step' }));
			    },
			  };
			  ```
			- `host.registerCommandPalette` adds a command to the command palette that `Cmd+Shift+P` opens, with a key if you give one. Your callback receives the edited block's name as `block`, or the selected blocks' names as `blocks`.
			- `host.registerCommandShortcut` binds a key to your code without adding a command to the palette.
			- `host.registerBlockContextMenuItem` adds an item to the menu that opens when you right-click a block's bullet. Your callback receives the block's name, as a `/` command's does. This item marks the block reviewed:
			- ```js
			  export default {
			    id: 'review',
			    apiVersion: 1,
			    setup(host) {
			      host.registerBlockContextMenuItem?.('Mark reviewed', ({ block }) =>
			        host.upsertBlockProperty(block, 'reviewed', true));
			    },
			  };
			  ```
			- `host.registerPageMenuItem` adds an item to the page items in More, the `...` button. Your callback receives the page's name in lower case as `page`, which `host.getPage` reads.
			- `host.registerUIItem` puts your own button in the header or beside the page title, drawn from an HTML template, and `host.provideModel` gives the functions its `data-on-click` attributes call.
			- `host.showMsg` tells the person what your plugin did in a notice at the top right, such as `host.showMsg('Copied 3 blocks')`, and `host.closeMsg` closes one.
			- A plugin that calls `host.useSettingsSchema` gets a settings form: a person opens it with `Settings: <plugin id>` in the command palette, and your plugin can open it with `host.showSettingsUI()`.
			- [[lsg/Ref/Plugin-Host-API]] describes `text`, `edit`, `insert`, `remove` and `setBlockCollapsed` and the results they settle with, the calls that type at the block editor's caret, and `registerSlashCommand`, `registerCommandPalette`, `registerCommandShortcut`, `registerBlockContextMenuItem`, `registerPageMenuItem`, `registerUIItem`, `provideModel`, `showMsg`, `closeMsg`, the settings calls and the settings form. It also describes `onMacroRendererSlotted`.
		- ### Draw a view where a block asks for one
		  collapsed:: true
			- Many Logseq plugins draw their own view inside a page: a block holds `{{renderer :kanban, todo}}`, and the plugin that handles `:kanban` draws there. `lsg` draws each such macro as an empty slot, and `host.onMacroRendererSlotted` calls your listener once for each slot, on the published site and in the live web view.
			- This module draws a short list where a block writes `{{renderer :checklist, pack, book, charger}}`:
			- ```js
			  export default {
			    id: 'checklist',
			    apiVersion: 1,
			    setup(host) {
			      host.onMacroRendererSlotted?.(({ element, arguments: [name, ...items] }) => {
			        if (name !== ':checklist') return;
			        const list = host.document.createElement('ul');
			        for (const item of items) list.append(Object.assign(host.document.createElement('li'), { textContent: item }));
			        element.append(list);
			      });
			    },
			  };
			  ```
			- `arguments` holds the macro's arguments, the renderer's name first, as Logseq passes them. Check the name and draw only for your own, so other plugins' slots stay theirs. A slot no plugin fills stays empty, as in Logseq.
			- In the live view, a slot's block that changes comes back with a new, empty slot, and the listener runs again for it. Stop timers and listeners with the `signal` the listener receives.
		- ### Publish with plugins from Rust
		  collapsed:: true
			- If you publish from a Rust program, set `SiteOptions::plugins` to the manifest paths. To run build-time code inside a Rust program instead of a separate process, add an in-process plugin to `SiteOptions::build_plugins`, as [[lsg/Ref/Build-Plugin-Protocol]] describes.
	- ## Examples
		- [`tests/fixtures/plugins/recorder`](https://github.com/codekiln/logseq-gardener/tree/main/tests/fixtures/plugins/recorder) is a complete browser plugin that uses every host function.
		- [`tests/fixtures/plugins/scratch-clear`](https://github.com/codekiln/logseq-gardener/tree/main/tests/fixtures/plugins/scratch-clear) is a live web view plugin that a garden lists in `:lsg/live-plugins`: a Clear button that empties a `Scratch:` block with `host.edit`.
		- [`tests/fixtures/plugins/episode-list`](https://github.com/codekiln/logseq-gardener/tree/main/tests/fixtures/plugins/episode-list) is a complete build plugin, with a browser module that reads its metadata.
		- [`examples/build_plugin.rs`](https://github.com/codekiln/logseq-gardener/blob/main/crates/logseq-gardener-sdk/examples/build_plugin.rs) registers an in-process build plugin.
