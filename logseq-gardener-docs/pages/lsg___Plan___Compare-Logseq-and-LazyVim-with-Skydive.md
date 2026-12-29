tags:: [[Diataxis/Explanation]]
see-also:: [[lsg/Ref/Logseq-Desktop-in-Neovim]], [[lsg/LazyVim-Logseq-Book-Plan]]

- # Compare Logseq and LazyVim with Skydive
	- The AI agents that work on `lsg` read Logseq's source code and drive LazyVim through tmux. They check LazyVim by looking for text they expect, and none of them can see Logseq Desktop. So they miss what a person notices at a glance. LazyVim drew the folded flashcards in lesson 04 of the book as `o │ o you open…`, with fold markers over the text, and no agent reported it until codekiln saw it ([Issue #1689 · Folded blocks look garbled: the fold line drops the tab indent, so markers draw over its text](https://github.com/codekiln/logseq-gardener/issues/1689), since fixed).
	- Skydive, an agent in ChatGPT's desktop app, sees the screen and uses the mouse and keyboard, as a person does. This plan has Skydive spend an hour on one feature area at a time: do each action in Logseq Desktop and in LazyVim side by side, report each difference and anything on screen that looks wrong or is hard to read, and open one GitHub issue with that report. An AI agent working on `lsg` then turns the report into issues. codekiln sets up each session and copies nothing out of the ChatGPT app. The reasons for spending Skydive's hour on `lsg` are in [Issue #1667 · Plan how to spend a weekly hour of a ChatGPT agent on lsg](https://github.com/codekiln/logseq-gardener/issues/1667).
	- ## Skydive's free hour ends on 2 January 2027
		- ChatGPT Plus includes Skydive free, for up to an hour a week at Default speed, only until 10 a.m. Pacific time on 2 January 2027. After that, Plus loses Skydive, even with minutes left ([Skydive holiday promo](https://help.openai.com/en/articles/20001753-skydive-holiday-promo)).
		- The free hour comes back seven days after the current week began, and the first week began when codekiln first used Skydive. If the hour comes back before 10 a.m. Pacific time on 2 January 2027, there is time for two sessions; otherwise, for one.
		- After the promo, ChatGPT Pro includes Skydive, and beyond Pro's allowance Skydive uses credits ([Using Skydive on Mac and Windows](https://help.openai.com/en/articles/20001745)). Whether to pay for more sessions is codekiln's call, and the report issues are the evidence for it.
	- ## What Skydive can do
		- These facts come from OpenAI's help pages, [Using Skydive on Mac and Windows](https://help.openai.com/en/articles/20001745) and [Skydive holiday promo](https://help.openai.com/en/articles/20001753-skydive-holiday-promo).
		- Skydive runs in the ChatGPT desktop app on Windows, or on a Mac with macOS 26 or later.
		- With permission, Skydive sees what is on the screen and clicks and types with its own pointer in an app on the computer. On a Mac, seeing the screen and clicking and typing are separate permissions.
		- Skydive takes a typed request; speaking is optional.
		- Its minutes count from when codekiln types the request or Skydive starts listening, and keep counting while it listens, even when nobody speaks.
		- The first time Skydive has used half of the week's allowance, it pauses the task, stops listening and asks whether to go on.
		- The help page asks you to watch what Skydive does, especially before it sends a message or shares something sensitive. Pressing Stop, or Esc twice on a Mac, ends a task.
		- The help pages name no browser, and say nothing about websites you are signed in to.
	- ## What this plan has Skydive do, and why
		- These are the plan's choices, not limits of Skydive. Each comes with its reason.
		- | Choice | Reason |
		  | --- | --- |
		  | Work on a fresh clone of this repository, with its `logseq-gardener-docs` folder as the graph. | The docs graph has links, namespaces, aliases and journals, so it shows every feature an area covers. Skydive may edit it freely, and never sees codekiln's own garden. |
		  | Check one feature area per session. | About 45 minutes is enough to try each action of one area in both apps and leaves time to write and file the report, and the area's page lists the actions and the LazyVim keys for them. |
		  | Report anything on screen that looks wrong or hard to read, in either app. | The other agents look for text they expect, so they missed the garbled fold lines in [Issue #1689 · Folded blocks look garbled: the fold line drops the tab indent, so markers draw over its text](https://github.com/codekiln/logseq-gardener/issues/1689). Skydive looks at the screen as a person does, so it can catch problems like that one. |
		  | Use only Logseq Desktop and LazyVim until the report is written. | The minutes go to comparing the apps, not to other windows. |
		  | Then open one issue with the whole report in Chrome, where codekiln is signed in to GitHub, on github.com/codekiln/logseq-gardener only. | The findings land on GitHub, where every agent working on `lsg` can read them and the history keeps them, and codekiln copies nothing out of the ChatGPT app. Chrome is an app on the computer like the other two, so Skydive can use it the same way; the first report issue shows that it can. |
		  | Open one report issue, not one issue per difference, and leave out the search for duplicates. | Searching for duplicates takes many minutes in a browser. An AI agent does it from the command line at no cost to Skydive's hour. |
		  | Start the issue's text with `AI (skydive): `. | codekiln's rule for AI posts from their account asks for it, so people and scripts can tell the issue from one codekiln wrote. |
		  | Don't ask questions and don't narrate. | Nobody is there to answer, and every minute spent narrating is a minute not spent comparing the apps. |
	- ## What each session checks
		- Sessions take the areas in this order:
		- | Area | Why it comes here |
		  | --- | --- |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages]] | Links are what codekiln does most in their journals, and the area is marked Partly. |
		  | The lesson merged most recently in [[lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers]] | The book comes first in [Standing priorities](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/priorities.md). Skydive follows the lesson's main path as a reader does and reports what looks wrong. [Issue #1689 · Folded blocks look garbled: the fold line drops the tab indent, so markers draw over its text](https://github.com/codekiln/logseq-gardener/issues/1689) was this kind of problem, in a lesson the other agents had checked. |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Journals]] | The area is marked Partly, and the Journals view is the subject of open issues such as [Issue #1393 · Show recent journals one after another, as Logseq's Journals view does](https://github.com/codekiln/logseq-gardener/issues/1393). |
		  | [[lsg/Ref/Logseq-Desktop-in-Neovim/Tasks]], then [[lsg/Ref/Logseq-Desktop-in-Neovim/Properties]] | Both are marked Partly and are the next most used. |
		  | The right sidebar | Its page is still to come. Skydive's list of what the sidebar does, with what LazyVim does for each, becomes the draft of that page. |
	- ## Set up and run a session
		- Once, on a computer that runs Skydive, install Logseq Desktop 0.10.15, the version `lsg` matches, and LazyVim with `lsg`'s plugin as [[lsg/How-To/Edit-a-Logseq-Graph-in-Neovim]] says. Clone [codekiln/logseq-gardener](https://github.com/codekiln/logseq-gardener) to a new folder, and open its `logseq-gardener-docs` folder in Logseq Desktop with Add a graph.
		- Each session, set up before you start Skydive, because its minutes run while it listens or acts:
		- 1. In the clone, throw away the last session's edits and get the newest pages with `git checkout -- . && git clean -fd && git pull`.
		  2. Open the graph in Logseq Desktop, and open the same folder in LazyVim in a terminal beside it.
		  3. Open Chrome, signed in to GitHub, on the repository's [new issue form](https://github.com/codekiln/logseq-gardener/issues/new), and leave it behind the other two windows.
		  4. Set Skydive to Default speed, paste the prompt below as text, and let it act. Typing uses fewer minutes than speaking.
		  5. Stay near the computer. The first time Skydive has used half the week's hour, it pauses and asks whether to go on: answer yes. At the end, watch it open the issue.
		- An AI agent working on `lsg` takes the issue from there, as "Turn a report issue into parity issues" below says.
	- ## The prompt for links and pages
		- ```text
		  You are checking where LazyVim with the lsg plugin differs from Logseq Desktop, and anything on screen that looks wrong. On the screen are Logseq Desktop showing a graph, a terminal running LazyVim on the same folder, and Chrome behind them. Until you write the report, use only Logseq and LazyVim. Both show a throwaway copy, so you may edit pages in it.
		  
		  Do not ask me questions and do not wait for me. Act without narrating. After about 45 minutes, stop, write the report and file it as the last step says.
		  
		  How to type in LazyVim: press Esc before each command below. To type text, press i, type, then press Esc. To put the cursor on a link, don't click it, because a click opens it: press ]r until the link is selected, or move with the arrow keys. \ is the backslash key, <Space> is the space bar, K is Shift-k, and Ctrl-o goes back. In a list that pops up, Enter opens the selected line and Esc closes the list. After a command that starts with :, press Enter. When Logseq has changed a file that LazyVim shows, type :e! and press Enter.
		  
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
		  
		  All the time, in both apps, watch for anything that looks wrong or is hard to read: text drawn over other text, borders or columns that don't line up, garbled fold lines, colours that hide text, a menu or popup cut off. For example, LazyVim once drew a folded block as "o │ o you open…", with markers over its text.
		  
		  Write the report in this form, most important first:
		  
		  AI (skydive): Compared Logseq Desktop and LazyVim on links and pages.
		  
		  ## <one-line summary of the difference>
		  - Action: <what you did>
		  - Logseq: <what Logseq showed or did>
		  - LazyVim: <keys you typed, and what LazyVim showed or did>
		  - Page: <the page you tried it on>
		  
		  ## Looks wrong: <one-line summary>
		  - App: <Logseq or LazyVim>
		  - Where: <the page, and the part of the screen>
		  - Seen: <what was on screen>
		  - Expected: <what you expected to see>
		  
		  After those findings, list the rows where LazyVim did the same as Logseq, and the rows you could not try, each with the reason.
		  
		  Last step: switch to Chrome, which shows the new issue form of github.com/codekiln/logseq-gardener. Give the issue the title "Skydive report: links and pages, <today's date>", paste the whole report as its description, and submit it. Do this once. Do not visit any other page or site, and do not comment on or change anything else on GitHub.
		  ```
	- ## Turn a report issue into parity issues
		- An AI agent working on `lsg` takes each issue whose title starts with "Skydive report". For each finding in the report:
		- 1. Look for the problem in the Gaps and plans table of the area's page, and search issues with `gh issue list --state all --search '<words from the summary>'`.
		  2. When an issue covers it, comment on that issue with what the report adds. If the report adds nothing, leave the issue alone.
		  3. When a row of the Gaps and plans table marks it Not planned, leave it.
		  4. Otherwise, try it in the graph with `mise run nvim:try --garden <path>`, and open an issue named the way the parity issues are, such as "Show how many places reference a block on the block, as Logseq does". Label a difference from Logseq `parity`, and add a row for it to the area page's Gaps and plans table. Label a problem that looks wrong `bug`. Say in the issue that Skydive found it, and link the report issue.
		- Then comment on the report issue with a link to each issue opened or updated, and close it. In a pull request, add a row to Sessions below, and replace the prompt above with one for the next area, built from that area's page. For a lesson session, build the prompt from the lesson's steps; its findings are all `bug` issues, with no Gaps and plans row.
	- ## Feedback on this plan
		- codekiln's comments on this plan, each with the change that answers it. All are on [Issue #1686 · Screen agent plan: keep Skydive's findings on GitHub, not in a chat window](https://github.com/codekiln/logseq-gardener/issues/1686).
		- | Date | codekiln wrote | What changed |
		  | --- | --- | --- |
		  | 2026-12-28 | On the line saying Skydive doesn't file issues: "i'm having a hard time understanding thi[s]" | "What Skydive can do" says Skydive can use GitHub in Chrome, and the plan has it open the report issue. |
		  | 2026-12-28 | On leaving the findings in the ChatGPT app: "why would we want to persist this information NOT in source control" | Skydive files its report as a GitHub issue, and codekiln copies nothing. |
		  | 2026-12-28 | "update the plan to clearly and simply disambiguate skydive's capabilities from what the plan is hypothetically proposing" | "What Skydive can do" holds only facts from OpenAI's help pages, and "What this plan has Skydive do, and why" holds the choices with their reasons. |
		  | 2026-12-28 | "'A Screen Agent's Parity Check' is basically cardboard in terms of meaning" | The page is now called Compare Logseq and LazyVim with Skydive. |
		  | 2026-12-28 | On garbled fold lines in lesson 04: "this is an example of the kind of thing I think skydive might detect" | The prompt asks Skydive to report anything that looks wrong or is hard to read, and a lesson session now comes second. |
	- ## Sessions
		- | Date | Area | Report issue |
		  | --- | --- | --- |
