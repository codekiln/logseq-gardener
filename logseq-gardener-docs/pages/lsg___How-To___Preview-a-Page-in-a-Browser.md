tags:: [[Diataxis/How-To]]
see-also:: [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]], [[lsg/How-To/Publish-Selected-Namespaces]]

- # How To Preview a Page in a Browser with the [[lsg/CLI]]
	- ## Overview
		- `lsg preview` shows a page of your garden in a browser as `lsg publish` would publish it, from the files on disk in your current checkout. In LazyVim, press [`\v`]([[lsg/Keymap/Backslash-v]]), for **v**iew, on a page of a Logseq graph, and the page opens in your browser.
		- The preview reads the garden once, which takes a few seconds on a large garden, and then renders each page the first time you ask for it. A page you have seen comes back at once, and so does the next page you open.
		- When you save a page with `:w`, the open page usually reloads with your change at once. The preview then reads the garden again in the background, which takes a few seconds on a large garden, and any other open page that the change touches, such as a page your new link points to, reloads when that is done. A change from git, the Logseq app or another program shows the same way, after up to a second on macOS, where the preview looks for changed files once a second.
	- ## Prerequisites
		- `lsg` and its Neovim plugin, set up as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] describes.
		- A garden with `logseq/config.edn` at its root.
	- ## Main Steps
		- ### 1. Open the page in a browser
			- Open a page of your garden in LazyVim and press [`\v`]([[lsg/Keymap/Backslash-v]]), or run `:Lsg preview`.
			- The first time, the plugin starts `lsg preview` for the garden and opens the page when the server is ready. Later pages in the same garden use the same server, until Neovim exits.
			- The preview shows the file as it is on disk. Write the buffer with `:w` to see your changes, or press [`\V`]([[lsg/Keymap/Backslash-Shift-v]]) for the live view, which shows them as you type; see [[lsg/How-To/See-a-Page-Live-in-a-Browser]].
		- ### 2. Keep the page open while you edit
			- Write the page with `:w`, and the page in the browser reloads with your change at once. A page reloads only when what it shows changes, so other open pages stay where they are.
			- Some changes show only after the preview has read the garden again, a few seconds later: a new page file, a change to the page's title or properties, a link, tag or property value that adds or removes a page with no file of its own, a new block id, a page whose blocks another page shows, a page with a query or flashcards, and a change to an asset or `logseq/config.edn`. When you run `lsg preview` in a terminal, it prints the file and the reason.
		- ### 3. Follow links from the page
			- Click a link on the page, and the preview shows the page it names, as the published site would. A page with no file shows too: a namespace such as `Fruit` when only `Fruit/Apple` has a file, a page that only links, tags or property values name, and a journal you haven't written. Each shows its title and, below it, the blocks that name it and its Hierarchy, when it has them.
			- The left sidebar leads to the journals feed, All pages and the graph view. The preview's own address, such as `http://127.0.0.1:40123/`, shows the journals feed, or All pages in a garden without journals.
			- The first time you open the graph view, the preview lays out the whole garden, which takes a few seconds on a large garden. Other pages still answer meanwhile. The preview keeps the layout in `lsg/graph-layout` under your cache folder, `$XDG_CACHE_HOME` or `~/.cache`, so the graph view opens at once afterwards, even after you restart the preview, until the garden's pages or links change. You can delete that folder at any time; the next time you open the graph view, the preview lays it out again.
		- ### 4. Search the garden
			- Click the search button in the page's header, or press Cmd-K on a Mac or Ctrl-K elsewhere, and type. The search dialog lists the pages whose names match and the blocks whose text matches, as the published site's search does. Pick a block, and its page opens at that block.
			- The first search after a change takes a few seconds on a large garden, while the preview builds the search files. Later searches answer at once.
			- The search finds pages marked `public:: false` too, because the preview shows them. [[lsg/Ref/Search-Dialog]] describes the dialog's keys and filters.
	- ## Optional Steps
		- ### Run the preview without Neovim
		  collapsed:: true
			- If you edit in another editor, or want the preview from a terminal, run `lsg preview` yourself.
			- Start the server in the garden, or pass `--graph`:
				- ```sh
				  lsg preview --graph ~/garden
				  ```
			- It prints an address such as `http://127.0.0.1:40123/`. Open `http://127.0.0.1:40123/_lsg/open?file=pages/Recipes.md` to see the page published from `pages/Recipes.md`; the address leads to the page's own URL, such as `/Recipes/`.
			- An editor can name each file it saves on the server's standard input, one path per line, so the page shows the change without waiting for the server to notice the change. Neovim's plugin does this.
			- A second `lsg preview` for the same garden prints the same address and shares the first one's server, on Linux and macOS. To run a server of its own, pass `--alone`, or name a port with `--port`.
		- ### Change how the preview looks with your garden's `custom.css`
			- The preview loads your garden's `logseq/custom.css` after `lsg`'s own styles, as Logseq does, so the rules you keep there for Logseq style the preview too. Save the file, and the open page reloads with the new styles. [[lsg/How-To/See-a-Page-Live-in-a-Browser]] gives an example rule, and [[lsg/How-To/Customize-a-Published-Site]] says how to publish the file with a site.
		- ### Preview from more than one Neovim
			- On Linux and macOS, every Neovim open to the same garden shares one preview server, so a second Neovim's [`\v`]([[lsg/Keymap/Backslash-v]]) opens its page at once instead of reading the garden again. A page you save in one Neovim reloads in the browser whichever Neovim opened it. The server stops a minute after the last Neovim using it exits. A worktree is a garden of its own and gets its own server.
	- ## What the preview leaves out
		- It shows every page, including one marked `public:: false`, because only you see the preview. `lsg publish` still withholds that page.
		- Site plugins, flashcards, offline reading and redirects from a page's old address are left out.
		- The server listens only on `127.0.0.1`, so only programs on your computer can reach it.
