tags:: [[Diataxis/How-To]]
see-also:: [[lsg/Ref/Command-Line]], [[lsg/Ref/Page-Titles]]

- # How To Look Up a Page File with the [[lsg/CLI]]
	- ## Overview
		- `lsg lookup` prints the source file of a page that you name by its title, one of its aliases, or a journal date, so an editor or a coding agent can open the file.
	- ## Prerequisites
		- `lsg`, installed as [[lsg/How-To/Install-with-mise]] shows.
		- A [[Logseq]] Markdown garden, and its filename format: `triple-lowbar` when its `logseq/config.edn` sets `:file/name-format :triple-lowbar`, otherwise `legacy`.
	- ## Main Steps
		- ### 1. Print a page's file
			- Pass the name, the garden folder and the filename format:
				- ```sh
				  lsg lookup nvim --graph ~/garden --filename-format triple-lowbar
				  ```
			- `lsg` prints the path of the page's file joined to `--graph` as you spelled it, such as `/Users/you/garden/pages/nvim.md`.
			- The name can be a title, a leading `alias::` name, or a journal date in the garden's journal title format, such as `2025-02-22`. [[lsg/Ref/Command-Line]] gives the matching rules.
			- **If no page matches**, `lsg` exits with status 1, prints nothing on stdout and says so on stderr. Check the spelling and `--filename-format`.
			- **If stderr lists files that were left out**, `lsg` could not read their title or journal date. Those files never match.
		- ### 2. Open the file in an editor
			- Pass the printed path to your editor:
				- ```sh
				  nvim "$(lsg lookup nvim --graph ~/garden --filename-format triple-lowbar)"
				  ```
	- ## Optional Steps
		- ### Handle several matches
		  collapsed:: true
			- If more than one path comes back, several pages share the name.
			- `lsg` prints every path, one per line in source-path order, and stderr says how many matched. Choose the file you want from the list.
		- ### Look up a name that looks like an option
		  collapsed:: true
			- If the page is named `help`, or its name starts with `-`, `lsg` would read the name as an option. Put the options first and `--` just before the name:
				- ```sh
				  lsg lookup --graph ~/garden --filename-format triple-lowbar -- help
				  ```
		- ### Read the result from a script
		  collapsed:: true
			- If a script reads the result, add `--format json` for a JSON result with each matching page's `title`, `path`, `relative_path`, `kind` and `matched_by`. [[lsg/Ref/Command-Line]] describes the fields.
