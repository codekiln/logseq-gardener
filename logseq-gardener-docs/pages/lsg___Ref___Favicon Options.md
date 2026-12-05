tags:: [[Diataxis/Reference]]
see-also:: [[lsg/Ref/Install Options]], [[lsg/Ref/Publish Options]]

- # Favicon Options Reference
	- ## Overview
		- A garden gives its published site a browser-tab icon with one top-level key in its own `logseq/config.edn`. Browsers show the icon in tabs, bookmarks and history. Logseq ignores the key.
		- ~~~clojure
		  :lsg/favicon {:svg "assets/favicon.svg" :png "assets/favicon-32.png" :ico "assets/favicon.ico" :apple-touch-icon "assets/apple-touch-icon.png"}
		  ~~~
		- A garden without the key builds the same site as before. `lsg publish` has no flag for favicons.
		- A site served under a path, such as a GitHub Pages project site at `/gitpa/`, needs the links this key writes: a browser that finds no link asks for `/favicon.ico` at the root of the host, which belongs to another site.
	- ## The key
		- | Entry | File | Written to |
		  | --- | --- | --- |
		  | `:ico` | An ICO file, which may hold several sizes such as 16, 32 and 48 pixels | `favicon.ico` |
		  | `:png` | A square PNG, such as 32 by 32 pixels | `lsg-favicon.png` |
		  | `:svg` | An SVG file | `lsg-favicon.svg` |
		  | `:apple-touch-icon` | A square PNG of 120 to 1,024 pixels; Apple's guidance uses 180 | `lsg-apple-touch-icon.png` |
		- Each entry is optional, and the map needs at least one. Each value is a path relative to the garden folder.
		- The build stops before it creates the output directory, exits 1 with empty stdout, and writes a message to stderr that names `logseq/config.edn`, the key and the problem, when:
			- the value is not a map, or the map is empty;
			- an entry other than the four above appears, such as `:icon`;
			- an entry is not a string, or repeats;
			- the key repeats, or sits inside another entry. It belongs at the top level.
		- ~~~text
		  logseq/config.edn: :lsg/favicon has the key :icon; the accepted keys are :ico, :png, :svg, :apple-touch-icon
		  ~~~
	- ## The files
		- `lsg` copies each file unchanged. It does not resize or convert an image. The build stops, naming the entry, the path and the check that failed, when:
			- the path is empty, absolute, holds `..` or a backslash, or the file resolves to a place outside the garden folder, as through a symlink;
			- the file does not exist or is not a regular file;
			- the file is larger than 100 KB;
			- the file does not match its entry: `:ico` needs an ICO header with at least one image, `:png` and `:apple-touch-icon` need a square PNG, and `:svg` needs text whose first element is `<svg`, after an optional XML declaration, comments and doctype.
		- A browser tab can be light or dark. An SVG with a filled background reads on both; an SVG can also change its colours with a `prefers-color-scheme` media query in its own `<style>`.
	- ## What the build writes
		- Each named file goes to the site root under the name in the table above. `favicon.ico` keeps its usual name, so a garden served at the root of a host also answers a browser's automatic request for it.
		- Every full page, which means the home page, the journals feed, All pages, the graph view, namespace pages and page folders, links the files in its head in this order, leaving out entries the key does not name:
		- ~~~html
		  <link rel="icon" href="favicon.ico"><link rel="icon" type="image/png" sizes="32x32" href="lsg-favicon.png"><link rel="icon" type="image/svg+xml" href="lsg-favicon.svg"><link rel="apple-touch-icon" href="lsg-apple-touch-icon.png">
		  ~~~
		- The PNG link's `sizes` is the PNG's own size. Browsers that show SVG favicons use the SVG; others use the PNG or the ICO.
		- All paths are relative to the site root, so they resolve through the `<base>` of a readable page and work under any path. Redirect pages and the fragments that scripts fetch carry no links. The files are not listed in [[lsg/Ref/Site Manifest]]. With `--readable-urls`, the names are reserved like the site's other generated files: a page titled `favicon.ico` stops the build.
	- ## With `:lsg/install`
		- [[lsg/Ref/Install Options]] adds an `apple-touch-icon` link to the app icon, `lsg-icon.png`. When `:lsg/favicon` also names an `:apple-touch-icon`, each page carries only that one link, to `lsg-apple-touch-icon.png`. The manifest still lists `lsg-icon.png`, so an installed app keeps the app icon.
	- ## Limits
		- Browsers keep a favicon in their own cache. After a garden changes an icon, a reader's browser can show the old one for a while.
	- ## Related
		- [[lsg/Ref/Publish Options]] lists the options of `lsg publish`.
		- [[lsg/Ref/Install Options]] describes the key that makes the site installable as an app.
