tags:: [[Diataxis/Explanation]]

- # Keymap `P`
	- In Visual mode in a Logseq graph, putting a URL over selected text on one line writes `[text](url)`, and putting other text on one line over a selected URL writes `[text](url)`, as pasting over selected text does in Logseq. Any other put, or a put with a count, runs the `P` you had before, such as yanky.nvim's, or Vim's own. When it replaces the selection, it leaves the register as it was, as Vim's `P` does.
	- In Normal mode, putting a YouTube, Loom, Vimeo or Bilibili URL writes `{{video url}}`, and putting a Twitter or X URL writes `{{twitter url}}`, as pasting such a URL does in Logseq, so the page plays the video or shows the tweet. The register keeps the bare URL, and the put skips yanky.nvim's [`p`]([[lsg/Keymap/p]]), so yanky can't cycle it through earlier yanks. On a lone `-`, `P` puts the text after a space, as typing does. Any other put runs the `P` you had before.
	- **Remember it:** **p**ut, Vim's name for paste.
	- **Comes from:** Vim; logseq-gardener adds the link and the embed ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]]
