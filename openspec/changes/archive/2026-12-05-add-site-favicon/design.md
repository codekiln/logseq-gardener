# Design

## Context

A published garden's pages carry no `<link rel="icon">`. With `:lsg/install`, a page links its 512-pixel app icon as `apple-touch-icon`, which iOS uses for a Home Screen icon, but desktop browsers do not use it for a tab. Without a link, a browser requests `/favicon.ico` at the root of the host. A GitHub Pages project site lives under a path, such as `https://codekiln.github.io/gitpa/`, so that request goes to the owner's root site and the garden cannot answer it.

Browsers choose among several `rel="icon"` links by type and size. A common set for a static site is an ICO file for older browsers, an SVG that stays sharp at every size, a small PNG for browsers that skip SVG favicons, and a 180-pixel PNG as `apple-touch-icon`. The gardens that asked for icons, gitpa and the encode garden, want exactly that set.

`:lsg/install` already shows the pattern this change follows: a top-level key in the garden's own `logseq/config.edn`, files checked before output, copied unchanged to fixed names at the site root, and linked with relative URLs so they resolve through a readable page's `<base>`.

## Goals / Non-Goals

**Goals:**

- A garden author names icon files once and every full page links them.
- The links work under a path prefix, with and without `--readable-urls`, and from disk.
- A mistake in the key or a file stops the build with a message that says what to fix.
- A garden without the key publishes the same files as before.

**Non-Goals:**

- Generating the icon sizes from one source image. Authors make the files with their own tools; `lsg` copies them.
- A favicon for the `lsg` documentation site. It can follow once the key ships.

## Decisions

### A separate `:lsg/favicon` key

A tab icon is wanted by gardens that are not installable, and an app icon has different rules (512 to 1,024 pixels, a manifest). Widening `:lsg/install` would make one key mean two things. The new key is independent: either key works alone.

### Named entries by format, each optional

The map holds `:svg`, `:png`, `:ico` and `:apple-touch-icon`, and needs at least one. Naming the entry by format lets `lsg` write the right `type` and check the file. A list of paths would leave `lsg` to guess each file's role from its extension. An unknown entry, such as `:icon`, fails with the accepted names, so a typo cannot silently drop an icon.

### File checks

Each path is checked as `:lsg/install` checks its icon: relative, inside the garden folder after symlinks resolve, a regular file. Each file is at most 100 KB, which leaves room for a detailed SVG and a multi-size ICO. Format checks read only the start of the file:

- `:ico`: the ICO header (reserved 0, type 1, at least one image).
- `:png`: a PNG header with a square image.
- `:apple-touch-icon`: a PNG header with a square image of 120 to 1,024 pixels. Apple's guidance uses 180 pixels; smaller files look blurred on a Home Screen.
- `:svg`: UTF-8 text whose first element, after an optional XML declaration, comments and a doctype, is `<svg`.

### Fixed output names

`favicon.ico` keeps its conventional name, so a garden served at the root of a host also answers the browser's automatic request. The others carry the `lsg-` prefix that other generated files use: `lsg-favicon.svg`, `lsg-favicon.png`, `lsg-apple-touch-icon.png`. Under `--readable-urls` the names are reserved like other generated files. They are not listed in `lsg-site.json`, as the install files are not.

### Head links and their order

The links go after the stylesheets and before the install tags, in this order: ICO, PNG with its `sizes`, SVG with `type="image/svg+xml"`, then `apple-touch-icon`. Browsers that support SVG favicons prefer it; the others fall back to the PNG or ICO. Redirect pages and fragments carry no links, as with install.

### One `apple-touch-icon` link

When both keys are set and the favicon key has `:apple-touch-icon`, the install tags leave out their own `apple-touch-icon` link. Two links with the same `rel` and no `sizes` leave the choice to the browser; the author who named a touch icon meant that file. The manifest still lists `lsg-icon.png`, so installed apps keep the app icon.

## Risks / Trade-offs

- [An author's SVG is unreadable in a dark tab] → The reference page says to give the SVG a filled background or a `prefers-color-scheme` style.
- [A browser caches an old favicon after an author changes it] → Out of `lsg`'s control; the reference page notes it.
- [The SVG check accepts a file that is not a valid SVG] → The check catches the likely mistake, naming a PNG or JPEG as `:svg`. A full XML parse would add a dependency for little gain.
