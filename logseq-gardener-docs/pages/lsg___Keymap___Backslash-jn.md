tags:: [[Diataxis/Explanation]]

- # Keymap `\jn`
	- Lists the results of the queries Logseq shows below today's journal, the queries listed under `:default-queries {:journals [...]}` in `logseq/config.edn`, in the quickfix list. Each item starts with its query's title. A new graph's config holds NOW and NEXT. NOW holds the tasks marked `NOW` or `DOING` on the journals of the last two weeks, today included, with priority `A` first. NEXT holds the tasks marked `NOW`, `LATER` or `TODO` on the journals of the six days after today. Each query runs as it does in a `#+BEGIN_QUERY` block, so you can change NOW and NEXT or add a Datalog query of your own over blocks or pages, with `or`, `not`, rules such as `(task ?b #{"TODO"})` and a task's `:block/scheduled`, `:block/deadline` or `:block/created-at`, with inputs such as `:-1w-ms`. A query that finds values, such as `:find (count ?b)`, gives one line for each value. A Datalog query with a form `lsg` doesn't run yet, such as `:block/uuid`, shows one line that says `lsg` can't run it yet. `:Lsg now` does the same.
	- **Remember it:** **j**ournal **N**OW and **N**EXT, beside [`\js`]([[lsg/Keymap/Backslash-js]]) for the scheduled list.
	- **Comes from:** logseq-gardener ([[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]])
	- **Learn it in:** [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/08-Track-Tasks]]
