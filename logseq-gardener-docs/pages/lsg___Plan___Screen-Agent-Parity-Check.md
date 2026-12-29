tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/LazyVim-Logseq-Book-Plan]]

- # Plan for a Screen Agent's Parity Check
	- An agent that can see a computer's screen and use its mouse and keyboard can do what the other agents on `lsg` can't: use Logseq Desktop and LazyVim side by side, the way a person does, and report where they differ. This plan spends an hour of such an agent on one feature area at a time from [[lsg/Ref/Logseq-Desktop-in-Neovim]], and turns what it finds into issues. The agent it plans for is Skydive, in ChatGPT's desktop app. The reasons for this plan are in [Issue #1667 · Plan how to spend a weekly hour of a ChatGPT agent on lsg](https://github.com/codekiln/logseq-gardener/issues/1667).
	- ## Skydive's free hour ends on 2 January 2027
		- Skydive is free on ChatGPT Plus for up to 60 minutes a week only until 10 a.m. Pacific time on 2 January 2027. After that, Plus loses Skydive, even with minutes left ([Skydive holiday promo](https://help.openai.com/en/articles/20001753-skydive-holiday-promo)).
		- The week starts when you first use Skydive, and the free hour comes back seven days later. If you first used Skydive before 10 a.m. Pacific time on 26 December 2026, a second free hour comes back before the promo ends; otherwise one session is left.
		- So the plan is to run the first session below before the promo ends, and a second one if the hour comes back in time. After the promo, Skydive costs credits by the minute, or comes with ChatGPT Pro ([Skydive setup guide](https://help.openai.com/en/articles/20001745)). Whether to pay for more sessions is codekiln's call; the issues the first session files are the evidence for it.
	- ## What Skydive Can Reach
		- Skydive works in the ChatGPT desktop app on macOS 26 or later or on Windows. It sees what is on the screen, and with permission it moves its own pointer and types in any app there ([Skydive setup guide](https://help.openai.com/en/articles/20001745)). It counts time, not tasks: the minutes run while it listens or acts.
		- It can use Logseq Desktop 0.10.15, the app `lsg` matches, and a terminal running LazyVim with `lsg`'s plugin, at the same time. No other agent on `lsg` sees both: workers read Logseq's source and drive LazyVim through tmux.
		- It can't file issues: OpenAI's pages describe no GitHub connection for it, and signing it in to GitHub as codekiln would let it act in their name. It writes its findings as a reply in the ChatGPT app, and a worker files them, as "File the findings" below says.
		- ChatGPT's cloud browser, which runs on OpenAI's computers, can't see either app, so it can only read the published docs site and GitHub. The other agents on `lsg` already read both, so the cloud browser adds little to this plan.
	- ## What Each Session Checks
		- Each session takes one feature area, in the order of [[lsg/Ref/Logseq-Desktop-in-Neovim]], which lists first the areas codekiln uses most in their journals. Skydive does each everyday action in Logseq, does the same in LazyVim with the key the area's page names, and reports each difference that the page's Gaps and plans table doesn't already list.
		- | Order | Session | Why this one |
		  | --- | --- | --- |
		  | First | [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]] | Links are what codekiln does most, and the area is marked Partly. |
		  | Next | [[lsg/Ref/Logseq-Desktop-in-Neovim/Journals]] | The area is marked Partly, and the Journals view is the subject of open issues such as [Issue #1393 · Show recent journals one after another, as Logseq's Journals view does](https://github.com/codekiln/logseq-gardener/issues/1393). |
		  | Then | [[lsg/Ref/Logseq-Desktop-in-Neovim/Tasks]], then [[lsg/Ref/Logseq-Desktop-in-Neovim/Properties]] | Both are marked Partly and come next in how often codekiln uses them. |
		  | Then | The right sidebar | Its page is still to come. Skydive's list of what the sidebar does, with what LazyVim does for each, becomes the draft of that page. |
		  | Last | A lesson of [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] | The book comes first in [Standing priorities](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/priorities.md), but a lesson needs only LazyVim, which workers already check through tmux. Skydive adds a reader's eye, which matters less than its view of Logseq Desktop. |
	- ## Set Up Before Each Session
		- Set up before you start Skydive, because its minutes run from when you start typing to it.
		- 1. Clone [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener) to a new folder. Its `logseq-gardener-docs` folder is the practice graph: it has links, namespaces, aliases and journals, and anything Skydive changes there is thrown away. Your own garden stays out of reach of Skydive's pointer.
		  2. Open `logseq-gardener-docs` in Logseq Desktop 0.10.15 with Add a graph.
		  3. Open the same folder in LazyVim with `lsg`'s plugin installed, as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] says, in a terminal beside Logseq.
		  4. Copy the session's prompt from below into ChatGPT's Skydive, and let it act.
		  5. When Skydive pauses halfway through the hour and asks whether to go on, answer yes.
		  6. Copy Skydive's report from the ChatGPT app and send it to a managing agent with: "File these Skydive findings as lsg/Plan/Screen-Agent-Parity-Check says."
		- These are the only steps codekiln does by hand. To run a later session, change the area's name and its rows in the prompt to the next area's, from that area's page.
	- ## The Prompt for the First Session
		- Paste this into Skydive as text. Typing uses fewer minutes than speaking, because Skydive counts the time it listens.
		- ```text
		  You are checking where LazyVim with the lsg plugin differs from Logseq Desktop, for the lsg project. On the screen are Logseq Desktop showing a graph, and a terminal running LazyVim on the same folder. Use only these two windows. Do not open a browser, a chat or email app, or any other app, and do not send anything anywhere. Both windows show a throwaway copy, so you may edit pages in it.
		  
		  Do not ask me questions and do not wait for me. Act without narrating. After about 45 minutes, stop and write the report.
		  
		  Area: links and pages. For each row below, first do the action in Logseq Desktop and note what you see. Then do it in LazyVim with the keys given (\ is the local leader, <Space> is the leader) and note what you see. Use a page with links, aliases and namespaced names, such as the page "lsg" and pages under "lsg/Ref".
		  
		  1. Link a page: type [[ and pick a page. LazyVim: type [[ and pick from the completion menu.
		  2. Follow a link: click it. LazyVim: ]r to select the next link, gd to open it, Ctrl-o to come back.
		  3. Preview a page: rest the pointer on a link. LazyVim: K on the link.
		  4. Linked references: scroll to the bottom of the page. LazyVim: gr.
		  5. Unlinked references: open them at the bottom of the page. LazyVim: \u.
		  6. Aliases: follow a link that names a page by its alias:: name. LazyVim: gd and K on that link.
		  7. Create a page: click a link to a page that does not exist. LazyVim: gd on such a link, and \p with a new name.
		  8. Rename and merge: rename a page, then rename a page to another page's title. LazyVim: <Space>cr in the page, then :wall.
		  9. Namespace hierarchy: look at the Hierarchy section of a page under a namespace. LazyVim: \h.
		  10. Open a page in the right sidebar: shift-click a link. LazyVim: \s on the link.
		  
		  Then try anything else you would do with links and pages in Logseq, and do the same in LazyVim.
		  
		  Report in this form, one block per difference, most important first:
		  
		  ## <one-line summary of the difference>
		  - Action: <what you did>
		  - Logseq: <what Logseq showed or did>
		  - LazyVim: <keys you typed, and what LazyVim showed or did>
		  - Page: <the page you tried it on>
		  
		  After the differences, list the rows where LazyVim did the same as Logseq, and the rows you could not try, each with the reason.
		  ```
	- ## File the Findings
		- A worker files the report as issues. For each difference in the report:
		- 1. Check whether the difference is already known: look for it in the Gaps and plans table of the area's page, and search issues with `gh issue list --state all --search '<words from the summary>'`.
		  2. When an issue covers it, add what the report shows that the issue doesn't, as a comment, or add nothing.
		  3. When a row of the Gaps and plans table marks it Not planned, leave it.
		  4. Otherwise, check it in the practice graph with `mise run nvim:try --garden <path>`, and open an issue labelled `parity` named the way the parity issues are, such as "Show how many places reference a block on the block, as Logseq does". Say in the issue that a screen agent found it, and add a row for it to the area page's Gaps and plans table.
		- Then the worker adds a row to Sessions below, a table of the date, the area and the issues filed,, in the same pull request as the table rows, so the next session takes the next area.
	- ## Sessions
		- No session has run yet. The worker who files a session's findings adds a row here, with the date, the area and the issues it filed.
