tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/LazyVim-Logseq-Book-Plan]]

- # Plan for a Screen Agent's Parity Check
	- An agent that sees a computer's screen and uses its mouse and keyboard can use Logseq Desktop and LazyVim side by side, as a person does, which no other agent working on `lsg` can. This plan spends an hour of such an agent on one feature area at a time from [[lsg/Ref/Logseq-Desktop-in-Neovim]], and turns the differences it finds into issues. The agent it plans for is Skydive, in ChatGPT's desktop app. The reasons for this plan are in [Issue #1667 · Plan how to spend a weekly hour of a ChatGPT agent on lsg](https://github.com/codekiln/logseq-gardener/issues/1667).
	- ## Skydive's free hour ends on 2 January 2027
		- ChatGPT Plus includes Skydive free, for up to 60 minutes a week at Default speed, only until 10 a.m. Pacific time on 2 January 2027. After that, Plus loses Skydive, even with minutes left ([Skydive holiday promo](https://help.openai.com/en/articles/20001753-skydive-holiday-promo)).
		- Your free hour comes back seven days after your current week began, and your first week began when you first used Skydive. If your hour comes back before 10 a.m. Pacific time on 2 January 2027, you have time for two sessions; otherwise, for one.
		- Run the links and pages session before the promo ends, and the journals session if your hour comes back in time. After the promo, ChatGPT Pro includes Skydive, and beyond Pro's allowance Skydive uses credits ([Skydive setup guide](https://help.openai.com/en/articles/20001745)). Whether to pay for more sessions is codekiln's call; the issues the sessions file are the evidence for it.
	- ## What Skydive can reach
		- Skydive works in the ChatGPT desktop app on macOS 26 or later or on Windows. It sees the screen and, with permission, uses the mouse and keyboard ([Skydive setup guide](https://help.openai.com/en/articles/20001745)). Its minutes run while it listens or acts.
		- It can use Logseq Desktop 0.10.15, the version `lsg` matches, and a terminal running LazyVim with `lsg`'s plugin, at the same time. The other agents that work on `lsg` read Logseq's source and drive LazyVim through tmux; none of them can see Logseq Desktop.
		- It doesn't file issues: signing it in to GitHub as codekiln would let it act in their name. It writes its findings as a reply in the ChatGPT app, and an agent working on `lsg` files them, as "File the findings" below says.
	- ## What each session checks
		- Each session takes one feature area. Skydive does each everyday action of the area in Logseq, does the same in LazyVim with the key the area's page names, and reports each difference. Sessions take the areas in this order, which follows [[lsg/Ref/Logseq-Desktop-in-Neovim]]:
		- | Area | Why it comes here |
		  | --- | --- |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]] | Links are what codekiln does most in their journals, and the area is marked Partly. |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Journals]] | The area is marked Partly, and the Journals view is the subject of open issues such as [Issue #1393 · Show recent journals one after another, as Logseq's Journals view does](https://github.com/codekiln/logseq-gardener/issues/1393). |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Tasks]], then [[lsg/Ref/Logseq-Desktop-in-Neovim/Properties]] | Both are marked Partly and are the next most used. |
		  | The right sidebar | Its page is still to come. Skydive's list of what the sidebar does, with what LazyVim does for each, becomes the draft of that page. |
		  | A lesson of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] | The book comes first in [Standing priorities](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/priorities.md), but a lesson needs only LazyVim, which other agents already check through tmux. Skydive's view of Logseq Desktop matters more. |
	- ## Set up and run a session
		- Once, on a computer that runs Skydive, install Logseq Desktop 0.10.15, and LazyVim with `lsg`'s plugin as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] says. Clone [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener) to a new folder. Its `logseq-gardener-docs` folder is the practice graph: it has links, namespaces, aliases and journals, and Skydive never sees your own garden. Open `logseq-gardener-docs` in Logseq Desktop with Add a graph.
		- Each session, set up before you start Skydive, because its minutes run while it listens or acts:
		- 1. In the clone, throw away the last session's edits and get the newest pages with `git checkout -- . && git clean -fd && git pull`.
		  2. Open the practice graph in Logseq Desktop, and open the same folder in LazyVim in a terminal beside it.
		  3. Set Skydive to Default speed, paste the prompt below as text, and let it act. Typing uses fewer minutes than speaking.
		  4. Stay near the computer: about halfway through the hour, Skydive pauses and asks whether to go on. Answer yes.
		  5. Copy Skydive's report from the ChatGPT app and send it to an agent session working on `lsg` with: "File these Skydive findings as lsg/Plan/Screen-Agent-Parity-Check says."
		- These are the only steps codekiln does by hand. The agent that files the findings also writes the next area's prompt here.
	- ## The prompt for links and pages
		- ```text
		  You are checking where LazyVim with the lsg plugin differs from Logseq Desktop. On the screen are Logseq Desktop showing a graph, and a terminal running LazyVim on the same folder. Use only these two windows. Do not open a browser, a chat or email app, or any other app, and do not send anything anywhere. Both windows show a throwaway copy, so you may edit pages in it.
		  
		  Do not ask me questions and do not wait for me. Act without narrating. After about 45 minutes, stop and write the report.
		  
		  How to type in LazyVim: press Esc before each key below. To type text, press i, type, then press Esc. To put the cursor on a link, don't click it, because a click opens it: press ]r until the link is selected, or move with the arrow keys. \ is the backslash key, <Space> is the space bar, K is Shift-k, and Ctrl-o goes back. In a list that pops up, Enter opens the selected line and Esc closes the list. After a command that starts with :, press Enter. When Logseq has changed a file that LazyVim shows, type :e! and press Enter.
		  
		  Area: links and pages. For each row below, first do the action in Logseq Desktop and note what you see. Then do it in LazyVim with the keys given and note what you see. Use the page "lsg" and the pages under "lsg/Ref", which have links and namespaced names.
		  
		  1. Link a page: type [[ and pick a page. LazyVim: type [[ in insert mode and pick from the completion menu.
		  2. Follow a link: click it. LazyVim: ]r to select the next link, gd to open it, Ctrl-o to come back.
		  3. Preview a page: rest the pointer on a link. LazyVim: K on the link.
		  4. Linked references: scroll to the bottom of the page. LazyVim: gr.
		  5. Unlinked references: open them at the bottom of the page. LazyVim: \u.
		  6. Aliases: on a new page, write [[Logseq Gardener]], an alias of the page lsg, and follow it. LazyVim: the same link, with gd and K.
		  7. Create a page: click a link to a page that does not exist. LazyVim: gd on such a link, and \p with a new name.
		  8. Namespace hierarchy: look at the Hierarchy section of a page under a namespace. LazyVim: \h.
		  9. Open a page in the right sidebar: shift-click a link. LazyVim: \s on the link.
		  10. Rename and merge, last: rename a page under "lsg/Ref", then rename another page to the title of a third. Use different pages in each app, and never rename "lsg". LazyVim: <Space>cr in the page, then :wall.
		  
		  Then try anything else you would do with links and pages in Logseq, and do the same in LazyVim.
		  
		  Report in this form, one block per difference, most important first:
		  
		  ## <one-line summary of the difference>
		  - Action: <what you did>
		  - Logseq: <what Logseq showed or did>
		  - LazyVim: <keys you typed, and what LazyVim showed or did>
		  - Page: <the page you tried it on>
		  
		  After the differences, list the rows where LazyVim did the same as Logseq, and the rows you could not try, each with the reason.
		  ```
	- ## File the findings
		- An AI agent working on `lsg` files the report as issues. For each difference in the report:
		- 1. Look for the difference in the Gaps and plans table of the area's page, and search issues with `gh issue list --state all --search '<words from the summary>'`.
		  2. When an issue covers it, comment with what the report shows that the issue doesn't, or add nothing.
		  3. When a row of the Gaps and plans table marks it Not planned, leave it.
		  4. Otherwise, check it in the practice graph with `mise run nvim:try --garden <path>`, and open an issue labelled `parity`, named the way the parity issues are, such as "Show how many places reference a block on the block, as Logseq does". Say in the issue that a screen agent found it, and add a row for it to the area page's Gaps and plans table.
		- In the same pull request, the agent adds a row to Sessions below with the date, the area and the issues filed, and replaces the prompt above with one for the next area, built from that area's page.
	- ## Sessions
		- | Date | Area | Issues filed |
		  | --- | --- | --- |
