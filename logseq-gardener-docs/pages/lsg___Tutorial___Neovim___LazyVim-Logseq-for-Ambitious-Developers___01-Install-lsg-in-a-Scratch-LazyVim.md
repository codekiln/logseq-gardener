tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/How To/Edit a Logseq Graph in Neovim]]

- # Tutorial: Install lsg in a Scratch LazyVim
	- ## What You'll Create
		- A second LazyVim, kept apart from yours, with `lsg`'s plugin installed, and a practice copy of this documentation graph open in it with the language server reading it.
	- ## Prerequisites
		- Neovim 0.12 or later, git, and what LazyVim itself needs, listed on [LazyVim's install page](https://www.lazyvim.org/installation).
		- `lsg` on your `PATH`, as [[lsg/How To/Install with mise]] shows. Check with `lsg --version`.
	- ## Learning Goals
		- You'll start Neovim with its own folders, so you can't hurt your own setup.
		- You'll install the plugin with one file.
		- You'll check that the server attached with one command.
	- ## Steps
		- ### 1. Make a LazyVim that reads its own folders
			- Neovim looks for its configuration in `~/.config/nvim`. The environment variable `NVIM_APPNAME` changes that folder's name, and the data, state and cache folders follow it. So a second LazyVim named `lsg-lazyvim` can sit beside yours and share nothing with it. Copy LazyVim's starter into it:
				- ```sh
				  git clone https://github.com/LazyVim/starter ~/.config/lsg-lazyvim
				  rm -rf ~/.config/lsg-lazyvim/.git
				  export NVIM_APPNAME=lsg-lazyvim
				  ```
			- The `export` lasts for this terminal window. Open every Neovim of this book from the same window, or run the `export` again. Without it, `nvim` opens your own config, which is the mistake this step is here to prevent.
		- ### 2. Install the plugin
			- Save this as `~/.config/lsg-lazyvim/lua/plugins/logseq-gardener.lua`:
				- ```lua
				  return {
				    { "codekiln/logseq-gardener", version = "*", opts = {} },
				  }
				  ```
			- LazyVim loads every file in `lua/plugins`, and lazy.nvim reads this entry as "install the latest release". `opts = {}` turns the plugin on with its defaults, which are meant to be good enough that you change nothing.
		- ### 3. Start Neovim once to install everything
			- ```sh
			  nvim
			  ```
			- LazyVim opens on its dashboard and installs its plugins and `lsg`'s, which takes a minute or so on a first start. Wait until the bottom line stops reporting downloads, then press `q` on the dashboard to quit.
		- ### 4. Make the practice graph
			- A Logseq graph is a folder that holds `logseq/config.edn`. This repository's documentation is one, in the folder `logseq-gardener-docs`. Take a copy you can change freely:
				- ```sh
				  git clone --depth 1 https://github.com/codekiln/logseq-gardener ~/lsg-practice
				  cd ~/lsg-practice/logseq-gardener-docs
				  rm -f journals/$(date +%Y_%m_%d).md
				  ls
				  ```
			- You'll see the graph's folders:
				- ```text
				  assets  journals  logseq  pages
				  ```
			- Pages live in `pages/`, one file each, and each day's journal lives in `journals/`. The documentation keeps a project log there, so today's journal may already hold an entry. The `rm` line removes it from your practice copy, so the journal you open in the next lesson starts empty.
		- ### 5. Open a page and check the server
			- ```sh
			  nvim pages/lsg.md
			  ```
			- The page's outline appears. Run `:Lsg status`, which stands for **Lsg** and **status**. A message appears at the top right:
				- ```text
				  lsg 0.0.132: /Users/you/lsg-practice/logseq-gardener-docs
				  102 pages and 7 journals, read in 52 ms
				  ```
			- Your version, path and counts will differ. If you see a path that ends in `logseq-gardener-docs`, the server is reading the graph.
			- If you see `lsg lsp is not attached to this buffer` instead, run `:checkhealth lsg`. Each warning gives its fix, and the usual cause is a Neovim that opened outside the graph folder: quit, `cd` to `~/lsg-practice/logseq-gardener-docs`, and open the page again.
			- You can also press `<Space>cl`, for **c**ode **l**anguage servers, type `logseq` to filter the list, and look for `logseq_gardener` with the graph folder as its root. Press `Esc` to close it.
			- I reach for `:Lsg status` first, because it answers in one line.
	- ## What You've Learned
		- `NVIM_APPNAME` gives Neovim a separate set of folders, the plugin file is one entry in `lua/plugins`, and `:Lsg status` says whether the server reads your graph.
		- Answer from memory before you move on: How do you start the scratch LazyVim? What does `:Lsg status` print when things work? Where would you look if it printed nothing useful? The answers are the `export` line, the graph's path, and `:checkhealth lsg`.
		- Next: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Capture-and-Nest-a-Thought]].
