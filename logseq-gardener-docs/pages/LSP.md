alias:: [[Language Server Protocol]]
tags:: [[Diataxis/Explanation]]

- # Language Server Protocol (LSP)
	- The Language Server Protocol is the standard way an [[IDE]] or editor learns how to do common actions in each programming language, such as completing a name, jumping to its definition or listing the places that use it. A separate program, a language server, knows the language, and the editor asks it questions over the protocol. See [Microsoft's overview of the protocol](https://microsoft.github.io/language-server-protocol/).
	- logseq-gardener's [[lsg/Language-Server]] answers the same questions about a [[Logseq/Graph]], so Neovim can follow a page link, list what links to a page and complete page names.
