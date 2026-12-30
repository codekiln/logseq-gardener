tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]]

- # Tutorial: Install lsg in Your LazyVim
	- ## Introduction
		- You add to a knowledge garden more often when it's open in the editor you already use all day.
		- You'll install `lsg`'s Neovim plugin, logseq-gardener, in the LazyVim you use every day, and end with a page of your Logseq graph open and logseq-gardener reading the graph.
		- Logseq is a note-taking app that keeps each page as a Markdown file. The plugin lets you edit those files in LazyVim and still get what the app gives you: `[[` completes a page name, `gd` follows a link to its page, `K` shows a page without leaving yours, `gr` lists the pages that link here, and `\jj` opens today's journal. Enter, `Tab` and `Shift-Tab` start, nest and lift the outline's bullets as they do in Logseq.
		- I wanted it because I write everything else in LazyVim, and switching to the Logseq app to follow one link pulled me away from what I was writing.
	- ## Prerequisites
		- LazyVim on Neovim 0.12 or later, and enough Vim to move around and edit: Normal and Insert mode, `A`, `o`, `G` and `Esc`. This book uses those keys without explaining them. If they're new to you, [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) helps you learn them first.
		- `curl` and `tar`, which most systems already have. The plugin downloads the `lsg` program with them, and runs `lsg` in the background to read your graph. On a platform without a prebuilt `lsg`, such as Linux on ARM, install `lsg` on your `PATH` as [[lsg/How-To/Install-with-mise]] shows, and check it with `lsg --version`.
		- A Logseq [[lsg/Graph]]. If you've never used Logseq: a graph is a folder of notes, called a graph because its pages link to each other. It looks like this:
			- ```text
			  your-graph/
			    logseq/config.edn   the graph's settings
			    pages/              one Markdown file per page
			    journals/           one Markdown file per day
			  ```
		- logseq-gardener treats a folder as a graph when the folder holds `logseq/config.edn`.
		- Each Markdown file is an outline: every line starts with `- `, and a line indented under another belongs to it. Logseq calls each of those lines a [[lsg/Block]].
		- If you don't have a graph yet, you can still install the plugin and read the Navigate lessons, which use this documentation graph. When you reach [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], the first lesson where you write in a graph, it shows how to set up a practice copy.
	- ## Learning Goals
		- You'll have your Logseq notes open in the editor you use all day, so you never have to switch apps to follow a link.
		- One command will tell you whether logseq-gardener has read your whole graph, and another will open again a message that closed before you could read it.
	- ## Steps
		- ### Where you are
			- In a terminal, in any folder, with no Neovim open, and this lesson open in a browser. Once the plugin is installed, you can read the later lessons in a LazyVim split, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] shows. Quit any Neovim you have open with `:qa` before step 2.
		- ### 1. Tell LazyVim to install the plugin
			- Save this as `~/.config/nvim/lua/plugins/logseq-gardener.lua`:
				- ```lua
				  return {
				    { "codekiln/logseq-gardener", version = "*", opts = {} },
				  }
				  ```
			- LazyVim loads every file in `lua/plugins`. lazy.nvim, the plugin manager LazyVim uses, reads this entry as "install the latest release of `codekiln/logseq-gardener`", and `opts = {}` activates the plugin with its default settings. If a default feels unintuitive or out of step with LazyVim, please [open an issue](https://github.com/codekiln/logseq-gardener/issues) and say what you expected.
			- My config already has this file, word for word. If yours does too, skip to step 3.
		- ### 2. Install the logseq-gardener Neovim plugin
			- Quit every Neovim you have open, then start it again:
				- ```sh
				  nvim
				  ```
			- lazy.nvim opens its window and downloads the plugin's latest release from GitHub. Then it runs the plugin's build step, which downloads the `lsg` program of the same release, the way [blink.cmp](https://github.com/saghen/blink.cmp#installation), the completion plugin [LazyVim uses by default](https://www.lazyvim.org/extras/coding/blink), downloads its own program. When lazy.nvim's window shows the install as done, press `q` (LazyVim, lazy.nvim) to close it, and `:qa` (Vim) to quit.
			- Later, `:Lazy` then `U` ([lazy.nvim's usage](https://lazy.folke.io/usage)), for **u**pdate, updates the plugin and its `lsg` together. I used to update them in two places, with a script of my own to keep them on one release; now `:Lazy` then `U` does it.
			- To take the plugin out again later, delete the file and run `:Lazy clean` (LazyVim, lazy.nvim).
		- ### 3. Open today's journal in your graph
			- Change to your graph's folder, the one with `logseq/` in it, and start Neovim with no file:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim
				  ```
			- My graphs are ghq clones, so for me that's `cd ~/ghq/github.com/codekiln/logseq-encode-garden`.
			- LazyVim's start screen, its dashboard, appears. Above LazyVim's own keymaps, such as `f` (LazyVim, snacks.nvim) for **f**ind file, a section named after your graph's folder lists logseq-gardener's keymaps for the screen:
				- `t`, for **t**oday's journal;
				- `a`, for Logseq's **A**ll pages, which starts `:Lsg page ` so you can type a page's name;
				- `F`, for Logseq's **F**lashcards;
				- `b`, for this **b**ook.
			- Below them, the graph's pages you opened recently wait on number keys.
			- To open today's journal, press `t` (logseq-gardener). Logseq Desktop opens a graph on today's journal too, so this is where both apps start. A journal you haven't written yet opens with one empty bullet, and its file appears only when you save.
			- To open a page you know instead, start Neovim on its file, such as `nvim pages/your-page.md`. The dashboard then stays closed, as it does for any file.
		- ### 4. Check that logseq-gardener reads your graph
			- In Normal mode, run `:Lsg status` (logseq-gardener). A message appears at the top right and closes again after a few seconds. The message is narrow, so it cuts off the end of a long path.
			- To read the whole message, press `<Space>snl` (LazyVim, Noice). That's a [[lsg/Keymap]], a short sequence of keys that runs an action: `Space`, then `s`, `n` and `l`, for **s**earch, **n**oice, **l**ast. Noice is the plugin LazyVim shows messages with, and this keymap opens its last message again, wide enough for the path:
				- ```text
				  lsg 0.0.136: /home/you/path/to/your-graph
				  412 pages and 380 journals, read in 95 ms
				  ```
			- Your version, path and counts will differ. If the path is your graph's folder, logseq-gardener is reading your graph. Press `q` (LazyVim, Noice) to close the window. `<Space>snh` (LazyVim, Noice), **s**earch **n**oice **h**istory, lists earlier messages too.
			- I tried `<Space>n` (LazyVim, snacks.nvim) first, the notification list, but it cuts the path off as well. `:messages` (Vim) shows nothing here, because Noice shows messages in its own windows instead.
			- If you see `lsg lsp is not attached to this buffer` instead, the background `lsg` isn't running for this page. Run `:checkhealth lsg` (Neovim's `:checkhealth`, with logseq-gardener's checks). Each warning gives its fix, and the usual cause is a Neovim that opened outside the graph folder: quit, `cd` to the folder with `logseq/` in it, and open the page again.
			- You can also press `<Space>cl` (LazyVim), for **c**ode **l**anguage servers, type `logseq` to filter the list, and look for `logseq_gardener` with the graph folder as its root. Press `Esc` to close it.
			- I reach for `:Lsg status` first, because it prints everything I need in one line.
		- ### 5. Open the next lesson in Neovim
			- The plugin came with this book, and the Navigate lessons are pages of it that you read in Neovim. Open the next one:
				- ```text
				  :Lsg tutorial 02
				  ```
			- The lesson's outline appears, and the tab bar shows its file name. `:Lsg tutorial` (logseq-gardener) opens the book, and with a lesson's number it opens that lesson. The name echoes Neovim's own tutorial, `:Tutor` (Neovim). Press Tab after `:Lsg tutorial ` to list the lesson numbers.
			- The lessons match the release of the plugin you installed, so their keymaps match what your plugin does. `:Lsg tutorial` opens them from a copy in Neovim's data folder, so a fold you close or a note you add stays there, and `:Lazy update` (LazyVim, lazy.nvim) still updates the plugin. The next `:Lsg tutorial` after an update brings the new lessons into the copy and keeps your changes, except on lines the new release also changed, where the release's text wins.
	- ## What You've Learned
		- The plugin is one file in `lua/plugins`, `t` on LazyVim's start screen in your graph's folder opens today's journal, `:Lsg status` shows whether logseq-gardener reads your graph, `<Space>snl` shows the whole message again, and `:Lsg tutorial` opens the book that came with the plugin.
		- Answer from memory, then open the answer to check. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph.
			- Where does the plugin file go? #card
			  collapsed:: true
				- `~/.config/nvim/lua/plugins/logseq-gardener.lua`.
			- How do you open today's journal when Neovim starts in your graph's folder? #card
			  collapsed:: true
				- Press `t`, for today, on LazyVim's start screen.
			- What does `:Lsg status` print when things work? #card
			  collapsed:: true
				- The `lsg` version and your graph's path, then how many pages and journals it read.
			- How do you read a message again after it's gone? #card
			  collapsed:: true
				- `<Space>snl` (LazyVim, Noice), for **s**earch, **n**oice, **l**ast.
			- How do you open lesson 02 in Neovim? #card
			  collapsed:: true
				- `:Lsg tutorial 02`, named like Neovim's own tutorial, `:Tutor`.
			- Where would you look if `:Lsg status` said it isn't attached? #card
			  collapsed:: true
				- `:checkhealth lsg`.
		- Next: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]], which you have open in Neovim now.
