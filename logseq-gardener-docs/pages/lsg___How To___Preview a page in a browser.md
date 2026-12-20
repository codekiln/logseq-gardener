tags:: [[Diataxis/How To]]
see-also:: [[lsg/How To/Edit a Logseq Graph in Neovim]], [[lsg/How To/Publish Selected Namespaces]]

- # How To Preview a page in a browser
	- ## Overview
		- `lsg preview` shows a page of your garden in a browser as `lsg publish` would publish it, from the files on disk in your current checkout. In LazyVim, press `\v`, for **v**iew, on a page of a Logseq graph, and the page opens in your browser.
		- The preview reads the garden once, which takes a few seconds on a large garden, and then renders each page the first time you ask for it. A page you have seen comes back at once, and so does the next page you open.
		- When a file in the garden changes, from Neovim, git, the Logseq app or another program, the preview reads the garden again and the open page reloads itself.
	- ## Prerequisites
		- `lsg` and its Neovim plugin, set up as [[lsg/How To/Edit a Logseq Graph in Neovim]] describes.
		- A garden with `logseq/config.edn` at its root.
	- ## Steps
		- ### 1. Open the page in a browser
			- Open a page of your garden in LazyVim and press `\v`, or run `:Lsg preview`.
			- The first time, the plugin starts `lsg preview` for the garden and opens the page when the server is ready. Later pages in the same garden use the same server, until Neovim exits.
			- The preview shows the file as it is on disk. Write the buffer with `:w` to see your changes.
		- ### 2. Keep the page open while you edit
			- Write the page, or change any file of the garden. The page in the browser reloads once the preview has read the garden again.
		- ### 3. Run the preview without Neovim
			- Start the server in the garden, or pass `--graph`:
				- ```sh
				  lsg preview --graph ~/garden
				  ```
			- It prints an address such as `http://127.0.0.1:40123/`. Open `http://127.0.0.1:40123/_lsg/open?file=pages/Recipes.md` to see the page published from `pages/Recipes.md`; the address leads to the page's own URL, such as `/Recipes/`.
	- ## What the preview leaves out
		- The preview shows pages that have a file. Namespace pages, pages that only links name, All pages, the journals feed and the graph view come later, as [Issue #1319 · Epic: live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319) plans.
		- It shows every page, including one marked `public:: false`, because only you see the preview. `lsg publish` still withholds that page.
		- Search, site plugins, flashcards and offline reading are left out.
		- The server listens only on `127.0.0.1`, so only programs on your computer can reach it.
