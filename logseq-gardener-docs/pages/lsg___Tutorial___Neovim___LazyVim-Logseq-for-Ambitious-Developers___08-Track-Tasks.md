tags:: [[Diataxis/Tutorial]]
see-also:: [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], [[lsg/Ref/Neovim-Cheat-Sheet]]

- # Tutorial: Track Tasks
	- ## Introduction
		- Tasks come up in the middle of a day's thoughts, and you can keep each one where it came up, next to the reason for it.
		- In today's [[lsg/Journal]], the block `- Read [[lsg/How-To/Install-with-mise]] first` becomes a task that you start and finish, with the time it took. Two new tasks follow it, each with a priority, a query block that lists every task you haven't finished, a date that puts one task in the list of what's due in the coming days, and starting the other puts it in the list of what's in progress.
	- ## Prerequisites
		- [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]] is done, and it ended with today's journal in the left window and this lesson in the right one.
	- ## Learning Goals
		- You'll turn any block into a task where you wrote it, in the middle of a day's thoughts, and mark it started and done without leaving the keyboard.
		- You'll see how long each task took, from the start and finish times saved beside it in your journal.
		- You'll mark which tasks matter most, list every task you haven't finished from one block, see what's due in the coming days before it's late, and list the tasks you've started.
	- ## Steps
		- ### Where you are
			- In Neovim, in your graph's folder, with today's journal in the left window and this lesson in the right one. Press `Ctrl-w h` (Vim) to move to the left window, in Normal mode: the bottom left of the screen shows `NORMAL`. If it shows `INSERT`, press `Esc`. The journal ends with the blocks you wrote in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]], with your own project, person and picture in place of the practice graph's:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ id:: 6b2a05b3-c427-4233-9159-00c6e3ac4aae
				  │ - Read [[lsg/How-To/Install-with-mise]] first
				  - Sketch of the plan: ![image.png](../assets/image_1797916245513_0.png)
				  ```
			- If your screen shows something else, quit with `:qa` (Vim) and open the two windows again:
				- ```sh
				  cd ~/path/to/your-graph
				  nvim pages/your-page.md
				  ```
				- In Neovim, run `:vertical Lsg tutorial 08` (logseq-gardener), then `:setlocal winfixbuf` (Neovim), then press `Ctrl-w h` (Vim) and [`\jj`]([[lsg/Keymap/Backslash-jj]]) (logseq-gardener) to open today's journal. If the journal no longer has the blocks, write the plan and `- Read [[lsg/How-To/Install-with-mise]] first` again as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/06-Link-the-Things-You-Keep]], then add the `id::` line and `- Sketch of the plan: …` as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]].
		- ### 1. Make a block a task
			- Press `G` (Vim) to go to the last line, `- Sketch of the plan: …`, then `-` (Vim) to go up to the line above, `- Read [[lsg/How-To/Install-with-mise]] first` ([`:help -`](https://vimhelp.org/motion.txt.html#-)). I don't press `k` here: LazyVim makes `k` move up one row of the screen ([LazyVim's keymaps](https://www.lazyvim.org/keymaps#general)), so when the image link wraps, `k` stays on it.
			- Press `\t` (logseq-gardener), for **t**ask. `\` is LazyVim's [[lsg/Local-Leader]], which starts logseq-gardener's keymaps. A word appears at the start of the block, and a message at the top right says `Workspace edit Mark as LATER`:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ id:: 6b2a05b3-c427-4233-9159-00c6e3ac4aae
				  │ - LATER Read [[lsg/How-To/Install-with-mise]] first
				  ```
			- That word is the task's marker. A block whose first word is a marker is a task, and Logseq draws it with a checkbox. Logseq has two pairs of markers, and you pick one with the setting `:preferred-workflow` in your graph's `logseq/config.edn`. With the default, `:now`, a task starts as `LATER` and becomes `NOW` when you start it. With `:todo`, it starts as `TODO` and becomes `DOING` ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L493-L502), [`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L9-L13)). logseq-gardener reads the same setting, so if your graph uses `:todo`, your block now starts with `TODO`, and the message says `Mark as TODO`. From here on I show the default markers, with the `:todo` ones in parentheses.
			- I make a task in the journal where the thought came up, next to the plan it belongs to. I don't keep a separate list: in step 7 you'll list the tasks from every page under a query.
			- `:Lsg task` (logseq-gardener) does what `\t` does.
		- ### 2. Start the task
			- Press `\t` again. `LATER` becomes `NOW` (or `TODO` becomes `DOING`), and three lines appear under the block's first line:
				- ```text
				  │ - NOW Read [[lsg/How-To/Install-with-mise]] first
				  │ │ :LOGBOOK:
				  │ │ CLOCK: [2026-12-22 Tue 09:14:05]
				  │ │ :END:
				  ```
			- The lines from `:LOGBOOK:` to `:END:` are the block's logbook, and the `CLOCK:` line holds the time you started, from your computer's clock. Logseq writes the same lines when you start a task in Logseq Desktop ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284)). If your graph's `logseq/config.edn` sets `:feature/enable-timetracking? false`, the marker changes and no logbook appears, and in step 3 you'll see no time after `DONE`.
			- If you start a task by mistake, or put it aside for later, `\T` (logseq-gardener), the capital of `\t`, puts it back: `NOW` becomes `LATER` (or `DOING` becomes `TODO`), and the `CLOCK:` line gets the time you stopped. A second `\T` starts the task again with a new `CLOCK:` line. In Logseq Desktop, a click on the small switch beside the marker does the same ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1877), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284)). Don't press it now: each pair of presses adds a `CLOCK:` line to the logbook, and the rest of this lesson shows the logbook with one. `:Lsg switch` (logseq-gardener) does what `\T` does.
			- Now do the task: read [[lsg/How-To/Install-with-mise]]. Press `0` (Vim) and `f[` (Vim) to put the cursor on the first `[` of `[[lsg/How-To/Install-with-mise]]`, and [`K`]([[lsg/Keymap/Shift-k]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]], to read its first lines. Press `Esc` to close the window.
		- ### 3. Finish the task
			- Press `\t` a third time. `NOW` (or `DOING`) becomes `DONE`, and the `CLOCK:` line gets the time you finished and how long the task ran:
				- ```text
				  │ - DONE Read [[lsg/How-To/Install-with-mise]] first 1m
				  │ │ :LOGBOOK:
				  │ │ CLOCK: [2026-12-22 Tue 09:14:05]--[2026-12-22 Tue 09:15:16] =>  00:01:11
				  │ │ :END:
				  ```
			- Neovim now strikes through the text of the block's first line, from `DONE` to the end, as Logseq crosses out a finished task. After the text, in grey, Neovim shows how long the task ran, such as `1m`, as Logseq shows it at the end of the block ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2242-L2267)). The grey text isn't in the file. Some terminals can't draw struck-through text. In one of those, the text after `DONE` still shows dimmer than the rest of the page.
			- Pressing `\t` on a `DONE` task takes the marker away and leaves a plain block. `\t` is the keymap for Logseq's shortcut `Cmd-Enter` (`Ctrl-Enter` on Linux and Windows), which steps a block through no marker, `LATER`, `NOW` and `DONE` (or `TODO`, `DOING` and `DONE`), and round again ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L270-L271), [`marker.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/marker.cljs#L40-L58)). Leave the task `DONE`.
			- Logseq also draws a checkbox before a task: one click marks it `DONE`, and a second click puts it back. `\d` (logseq-gardener), for **d**one, is that click. Press `\d` now: `DONE` becomes `LATER` (or `TODO`), and the message says `Workspace edit Mark as LATER`. The logbook stays as it was. Press `\d` again, and the task is `DONE` once more ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L731)).
			- I press `\t` for a task I time, so the logbook records when I started, and `\d` for a task I finish in one go, such as a reply I just sent. `\d` takes a `LATER` task straight to `DONE`, without the `NOW` step and without a `CLOCK:` line. `:Lsg done` (logseq-gardener) does what `\d` does.
			- Some of my tasks come back, such as watering the plants every few days. I give each one a date with a repeater on the line under it, such as `SCHEDULED: <2026-12-22 Tue .+3d>`, where `.+3d` moves the date three days at a time until it's after now. On a task like that, `\d` keeps the task open. Done on 2026-12-22, the date moves to `2026-12-25 Fri`, and done later, to the first of those three-day steps after now. The message says `Workspace edit Mark as DONE and repeat on 2026-12-25 Fri`, and the logbook gets a line such as `* State "DONE" from "LATER" [2026-12-22 Tue 09:20]`, the record that I did it. A click on Logseq's checkbox does the same ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L676-L718), [`repeated.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L84-L108)). [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] shows how to write a date, and the repeaters that start with `+` and `++`.
			- `\t` writes `DONE` and leaves the date, as Logseq's `Cmd-Enter` does, so I press `\d` for a repeating task.
		- ### 4. Turn off the line through finished tasks
			- Press `<Space>uX` (logseq-gardener). That's `Space`, then `u`, then `X` (that's `Shift+x`). A notification at the top right says `Disabled Line Through Finished Tasks`, and the line through `DONE Read …` goes away. Press `<Space>uX` again: the notification says `Enabled Line Through Finished Tasks`, and the line comes back.
			- `<Space>u` is LazyVim's group of switches for what the screen shows, such as `<Space>uw` for wrapping long lines ([LazyVim's keymaps](https://www.lazyvim.org/keymaps)). logseq-gardener adds its switch to the group, with **X** for crossing a finished task out. Press `<Space>u` and wait: the menu that opens lists `X` as `Disable Line Through Finished Tasks` while the line is on, and as `Enable Line Through Finished Tasks` while it's off. Press `Esc` to close the menu.
			- I leave the line on. When I reread a long journal, the line through each finished task makes the unfinished ones easier to spot. I switch it off when I want to read what a finished task said.
		- ### 5. Make two tasks at once
			- Press `G` to go to the last line, `- Sketch of the plan: …`, and [`o`]([[lsg/Keymap/o]]) (logseq-gardener) to start a new block below it, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]]. Type `Ask Sam which page to read next`, with your own person's name. Press `Esc`, then `o` again, and type `Write the first page of the project log`. Press `Esc` to go back to Normal mode.
			- Press `V` (Vim) to select the line `- Write the first page of the project log`, then `k` to add the line above it. Press `\t`. Both blocks become tasks, the message says `Workspace edit Move 2 blocks to their next task state`, and Neovim leaves Visual mode:
				- ```text
				  - LATER Ask Sam which page to read next
				  - LATER Write the first page of the project log
				  ```
			- On a selection, `\t` moves each block one step from its own marker, so a `LATER` block in the selection would become `NOW` while a plain block becomes `LATER`. Logseq's `Cmd-Enter` (`Ctrl-Enter` on Linux and Windows) does the same for selected blocks ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L745-L772)).
		- ### 6. Give each task a priority
			- The cursor is on `- LATER Ask Sam which page to read next`. Press `\a` (logseq-gardener). The block gets the priority `[#A]` after its marker, and the message says `Workspace edit Set priority A`. Press `j` to go down to `- LATER Write the first page of the project log`, and press `\c`, for priority C:
				- ```text
				  - LATER [#A] Ask Sam which page to read next
				  - LATER [#C] Write the first page of the project log
				  ```
			- Each priority keymap is the priority's letter: `\a` for **A**, the highest, `\b` for **B** and `\c` for **C**. Logseq writes the same `[#A]`, `[#B]` and `[#C]` from its `/A`, `/B` and `/C` commands ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L271-L274)). A priority keymap on a block that already has a priority replaces it. The priority keymaps work on a selection too, as `\t` does.
			- Writing the project log matters more than I thought. Type `:Lsg priority B` (logseq-gardener) and press Enter: `[#C]` becomes `[#B]`. `:Lsg priority` takes the priority's letter: A, B or C.
			- To take a priority away, delete it, such as with `daW` (Vim) with the cursor on `[#B]`.
		- ### 7. List the tasks you haven't finished
			- Logseq finds tasks with a query: a block that holds `{{query …}}` shows the blocks that match it ([`query_dsl.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L279-L297)). `(task LATER NOW)` matches every block in the graph whose marker is `LATER` or `NOW`.
			- You don't need to remember the filters' names. After the `(` in `{{query (`, the completion menu (logseq-gardener) lists every filter that Logseq's query builder lists under a query, starting with `property`, `task` and `priority`, each with an example such as `(task TODO DOING)` ([`builder.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/query/builder.cljs#L11-L25)). After a filter's name and a space, the menu lists that filter's values: after `task `, the markers, such as `NOW`, `LATER` and `DONE`. So in the next instruction you can type `{{query (ta`, press Enter on `task` in the menu, then type `L` and press Enter on `LATER`.
			- Press `G` and `o` to start a new block after the last line, and type `{{query (task LATER NOW)}}`. If your graph uses `:todo`, type `{{query (task TODO DOING)}}`. LazyVim adds the closing `)` and `}` as you type each opening one ([mini.pairs](https://github.com/echasnovski/mini.pairs)), and typing a closing one steps over it, so the line reads as you typed it. Press `Esc`.
			- When you press `Esc`, the tasks the query matches appear under it, behind a heavy bar `┃`, as Logseq Desktop shows them under the query on the page. The first line reads `Live query`, then the number of tasks it found. Under it, today's journal's title stands above your two new tasks, and every other page with a `LATER` or `NOW` task follows with its own title, journals first and newest first. `DONE Read [[lsg/How-To/Install-with-mise]] first` is missing, because the query matches only `LATER` and `NOW`. The lines are drawn on the screen and aren't in the file, so the cursor skips them, as it skips the lines under an embed in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]]. The list updates after each change; while you type, it waits until you leave Insert mode, so it never slows your typing.
			- To open one of the tasks, press [Enter]([[lsg/Keymap/Enter]]) (logseq-gardener) in Normal mode with the cursor on the query's line, as you'd click a result in Logseq. A picker lists the tasks, each after its page's title. Type part of a task to narrow the list, and press Enter to open its page with the cursor on the task. Press `Ctrl-o` (Vim) to come back to the query, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/02-Follow-a-Link-and-Come-Back]]. [`gr`]([[lsg/Keymap/gr]]), as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/03-See-What-Links-Here]], lists the same tasks in the `Lsp References` picker.
			- [`<Space>uQ`]([[lsg/Keymap/Space-u-Shift-q]]) (logseq-gardener) hides the list and shows it again. **Q** is for **q**uery, and it sits beside [`<Space>uM`]([[lsg/Keymap/Space-u-Shift-m]]) for embeds, from [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]], in LazyVim's `<Space>u` group of switches ([LazyVim's keymaps](https://www.lazyvim.org/keymaps)).
			- I keep a query like this one on a page I open every morning, and the tasks I wrote in last week's journals are waiting under it.
			- Logseq lets you click a result under the query and edit it there, and the change goes to the result's own page ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L83-L96)). In Neovim, press [`\qe`]([[lsg/Keymap/Backslash-qe]]) (logseq-gardener) with the cursor on the query's line, for **q**uery **e**dit. The window shows the query's results in a buffer of their own. The first line reads `# Live query ·` and the number of tasks, and each task comes after a line that starts with `##` and its page's title. You can change a task's lines there, and `:w` (Vim) saves each task you changed to its own page. When that page has changes you haven't saved, as today's journal has now, logseq-gardener saves nothing and shows a message that names the page: save the page, then type `:w` again. For now, change nothing, and press `Ctrl-^` (Vim) to go back to today's journal, with the cursor on the query's line.
		- ### 8. See what's due in the coming days
			- Logseq shows a list titled "SCHEDULED AND DEADLINE" on today's journal. It holds each task not yet done that is scheduled or due from today through the next seven days ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1285-L1318)). In Neovim, a keymap lists the same tasks.
			- Press `-` (Vim) to go up from the query to `- LATER [#B] Write the first page of the project log`. Press `A` (Vim) to type at the end of the line, type a space and `/sched`, and press Enter on `Scheduled` in the completion menu. logseq-gardener removes `/sched` and puts today's date on a line of its own under the block, as Logseq's `/Scheduled` does ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L266-L269)). Press `Esc` to go back to Normal mode. With your own date, the block reads:
				- ```text
				  - LATER [#B] Write the first page of the project log
				    SCHEDULED: <2026-12-22 Tue>
				  ```
			- Press [`\js`]([[lsg/Keymap/Backslash-js]]) (logseq-gardener), for **j**ournal **s**cheduled: it sits beside `\jj`, which opens today's journal. The quickfix window ([`:help quickfix`](https://vimhelp.org/quickfix.txt.html#quickfix)) opens across the bottom of the screen. One line ends with `LATER [#B] Write the first page of the project log  SCHEDULED: <2026-12-22 Tue>`, with your date, and the other lines are the blocks of your graph scheduled or due in the coming week that aren't `DONE` or `CANCELED`, with a marker or without one. Press Enter (Vim) on a line to jump to its block, and `:cclose` (Vim) to close the window.
			- Logseq draws this list under today's journal by itself. In Neovim it appears when I ask for it, so I press `\js` right after `\jj` each morning. A task with a repeater, such as `<2026-12-22 Tue .+1d>`, stays in the list after its day has passed, as it does in Logseq ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1302-L1312)). A graph whose `logseq/config.edn` sets `:scheduled/future-days 14` looks two weeks ahead ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L526-L529)).
			- `:Lsg scheduled` (logseq-gardener) does what `\js` does.
		- ### 9. See what's in progress and what's next
			- Below today's journal, Logseq shows two more lists, titled "NOW" and "NEXT". NOW holds the tasks you've started, marked `NOW` or `DOING`, in the journals of the last two weeks, with priority A first. NEXT holds the tasks marked `NOW`, `LATER` or `TODO` in the journals of the six days after today. Both lists come from the queries Logseq writes into a new graph's `logseq/config.edn`, under `:default-queries` ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)).
			- Press `\jj` to come back to today's journal, in case Enter in the quickfix list took you to another page. Press `G` to go to the query on the last line, then type `?Ask` (Vim) and press Enter to search back up to `- LATER [#A] Ask Sam which page to read next` ([`:help ?`](https://vimhelp.org/pattern.txt.html#%3F)). Press `\t` to start the task, as in step 2: `LATER` becomes `NOW` (or `TODO` becomes `DOING`), and a logbook with a `CLOCK:` line appears under it.
			- Press [`\jn`]([[lsg/Keymap/Backslash-jn]]) (logseq-gardener), for **j**ournal **N**OW and **N**EXT, beside `\js`. The quickfix window opens with a line that ends with `🔨 NOW: NOW [#A] Ask Sam which page to read next`, and a line for each other task you started in the last two weeks' journals. Each task's text starts with its list's `:title` in `logseq/config.edn`, `🔨 NOW:` or `📅 NEXT:`. A `LATER` or `TODO` task in tomorrow's journal, which [`\jt`]([[lsg/Keymap/Backslash-jt]]) (logseq-gardener) opens, shows under `📅 NEXT:`. Press Enter on a line to jump to its task, `:cclose` to close the window, and `\jj` to come back to today's journal. In the practice graph, `\jn` says `Today's queries found nothing`: its `logseq/config.edn` has no `:default-queries`, so Logseq shows no lists below its journal either.
			- I press `\jn` after `\js` each morning: `\js` shows what has a date, and `\jn` shows the tasks I've started. When you change `:default-queries` in `logseq/config.edn`, Logseq shows your queries instead, and so does `\jn`.
			- **Not yet:** Logseq runs any Datalog query you put under `:default-queries`; `\jn` runs a Datalog query over blocks only when it is the NOW or NEXT that Logseq writes into a new graph, and shows any other as one line that says `lsg` can't run it yet. See [Issue #1741 · Run an advanced Datalog query over blocks, as Logseq does, not only over pages](https://github.com/codekiln/logseq-gardener/issues/1741).
			- `:Lsg now` (logseq-gardener) does what `\jn` does.
		- ### 10. Save the journal
			- Type `:wall` (Vim) and press Enter, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]], to save today's journal. The journal ends with:
				- ```text
				  - Plan the next step for [[lsg]] with [[Person/Sam-Rivera]]
				  │ id:: 6b2a05b3-c427-4233-9159-00c6e3ac4aae
				  │ - DONE Read [[lsg/How-To/Install-with-mise]] first
				  │ │ :LOGBOOK:
				  │ │ CLOCK: [2026-12-22 Tue 09:14:05]--[2026-12-22 Tue 09:15:16] =>  00:01:11
				  │ │ :END:
				  - Sketch of the plan: ![image.png](../assets/image_1797916245513_0.png)
				  - NOW [#A] Ask Sam which page to read next
				    :LOGBOOK:
				    CLOCK: [2026-12-22 Tue 09:24:40]
				    :END:
				  - LATER [#B] Write the first page of the project log
				    SCHEDULED: <2026-12-22 Tue>
				  - {{query (task LATER NOW)}}
				  ```
			- Keep these tasks. If you'd rather not keep them, delete the blocks you added with `dd` (Vim). Then, on `- DONE Read [[lsg/How-To/Install-with-mise]] first`, delete `DONE ` and the lines from `:LOGBOOK:` to `:END:` under it, and run `:wall`. In the practice graph, they go when you delete the copy, as [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/05-Capture-and-Nest-a-Thought]] says.
	- ## What You've Learned
		- You can now keep track of what to do where you write it. `\t` makes a block a task and moves it on, from `LATER` to `NOW` to `DONE`, or from `TODO` to `DOING` to `DONE` if your graph sets `:preferred-workflow :todo`. When you start and finish a task, logseq-gardener writes both times in the block's logbook. `\d` marks a task `DONE` in one press, and opens a `DONE` task again, as a click on Logseq's checkbox does; on a task whose date repeats, it moves the date forward and keeps the task open. `\T` puts a started task back to `LATER` or `TODO`, as a click on the switch beside Logseq's marker does. On a selection, `\t` moves each block one step. `\a`, `\b` and `\c` give a task its priority, and `:Lsg priority` changes it. `<Space>uX` switches the line through finished tasks off and on. A `{{query (task LATER NOW)}}` block shows your unfinished tasks under it, Enter on it opens one, and `<Space>uQ` hides them and shows them again; `\js` lists the ones scheduled or due in the coming days, and `\jn` lists the ones you've started and the ones in the coming week's journals, as Logseq's NOW and NEXT lists do.
		- Press `Ctrl-w l` (Vim) to move to this lesson's window. Answer from memory, then press `za` (Vim) on a question to check, as in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/04-Find-a-Page-a-Keymap-and-a-Fold]]. Each question is a flashcard in the deck of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]], and [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] shows how to write and review cards in your own graph. `za` changes this page, so run `:edit!` (Vim) when you've checked them.
			- Which keymap makes a block a task, and what does each further press do? #card
			  collapsed:: true
				- `\t` (logseq-gardener), for **t**ask. It writes `LATER`, then `NOW`, then `DONE`, then takes the marker away; with `:preferred-workflow :todo`, the markers are `TODO`, `DOING` and `DONE`.
			- Which keymap marks a `LATER` task done in one press, and what does it do on a `DONE` task? #card
			  collapsed:: true
				- `\d` (logseq-gardener), for **d**one. On a `DONE` task it puts back `LATER`, or `TODO` with `:preferred-workflow :todo`.
			- What does `\d` do on a task scheduled `<2026-12-22 Tue .+3d>`? #card
			  collapsed:: true
				- It keeps the task open, moves the date three days at a time until it's after now, and records `State "DONE"` in the logbook. `\t` would write `DONE` and leave the date.
			- Which keymap puts a `NOW` task back to `LATER`? #card
			  collapsed:: true
				- `\T` (logseq-gardener), the capital of `\t`. It puts `NOW` back to `LATER`, or `DOING` back to `TODO`, and closes the `CLOCK:` line; a second press starts the task again.
			- Where does the journal keep the time a task started and finished? #card
			  collapsed:: true
				- In a `CLOCK:` line in the block's logbook, between `:LOGBOOK:` and `:END:`, under the block's first line.
			- How do you give a task priority A, and how do you change it to B? #card
			  collapsed:: true
				- `\a` (logseq-gardener) writes `[#A]`; `\b` or `:Lsg priority B` writes `[#B]` in its place.
			- Which keymap switches the line through finished tasks off and on? #card
			  collapsed:: true
				- `<Space>uX` (logseq-gardener), in LazyVim's `<Space>u` group of switches, with **X** for crossing a task out.
			- How do you list every task you haven't finished? #card
			  collapsed:: true
				- Write a block `{{query (task LATER NOW)}}`, or `{{query (task TODO DOING)}}`: the tasks show under it. Enter on the query's line opens one.
			- Which keymap hides the results under a query, and shows them again? #card
			  collapsed:: true
				- `<Space>uQ` (logseq-gardener), with **Q** for **q**uery, beside `<Space>uM` for embeds.
			- Which keymap lists the tasks scheduled or due in the coming days? #card
			  collapsed:: true
				- `\js` (logseq-gardener), for **j**ournal **s**cheduled. It puts the open tasks scheduled or due from today through the next seven days in the quickfix list, as Logseq's list on today's journal shows them.
			- Which keymap lists the tasks you've started, as Logseq's NOW list below today's journal does? #card
			  collapsed:: true
				- `\jn` (logseq-gardener), for **j**ournal **N**OW and **N**EXT. It lists the results of the queries below today's journal in the quickfix list: in a new graph, the `NOW` and `DOING` tasks of the last two weeks' journals, then the `NOW`, `LATER` and `TODO` tasks of the coming week's journals.
		- Next you'll turn what you want to remember into flashcards in today's journal, and review them when they're due. In this lesson's window, run `:edit! %:h/lsg___Tutorial___Neovim___LazyVim-Logseq-for-Ambitious-Developers___09-Remember-What-You-Learn.md` to open [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/09-Remember-What-You-Learn]] in this window, as at the end of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/07-Tag-and-Reference-Blocks]].
