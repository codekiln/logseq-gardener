-- Logseq's outline keys from the plugin's `editing` option, on a scratch page of a copy of the
-- LSP fixture garden. Run by `mise run lsp:nvim-check`; `nvim:lazyvim-check` runs the Tab and
-- Enter steps inside LazyVim, where blink.cmp sets its own Tab and Enter.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function lines()
  return vim.api.nvim_buf_get_lines(0, 0, -1, false)
end

local function expect(want, what)
  if not vim.deep_equal(lines(), want) then
    fail(what .. " left\n" .. table.concat(lines(), "\n") .. "\nexpected\n" .. table.concat(want, "\n"))
  end
end

local function reset(content)
  vim.api.nvim_buf_set_lines(0, 0, -1, false, content)
end

local function type_keys(keys)
  vim.api.nvim_feedkeys(vim.keycode(keys), "mtx", false)
end

vim.cmd.edit("pages/Outline scratch.md")
vim.bo.filetype = "markdown"
-- Tab and Shift+Tab ask the server how to move a block, so wait until it has read the garden.
local attached = vim.wait(20000, function()
  return require("lsg.server").client(0) ~= nil
end, 50)
if not attached or not require("lsg.server").status(0) then
  fail("lsg lsp did not attach to pages/Outline scratch.md")
end
if vim.fn.maparg("<Tab>", "i", false, true).buffer ~= 1 then
  fail("<Tab> is not mapped in insert mode in a Logseq graph buffer")
end

-- Tab in insert mode indents a block with its children under the block before it.
reset({ "- Apple", "- Pear", "\t- Asian" })
vim.api.nvim_win_set_cursor(0, { 2, 3 })
type_keys("i<Tab><Esc>")
expect({ "- Apple", "\t- Pear", "\t\t- Asian" }, "<Tab> on - Pear")
-- Shift+Tab outdents it again.
vim.api.nvim_win_set_cursor(0, { 2, 3 })
type_keys("i<S-Tab><Esc>")
expect({ "- Apple", "- Pear", "\t- Asian" }, "<S-Tab> on - Pear")
io.stdout:write("<Tab> and <S-Tab> in insert mode indent and outdent - Pear with its child\n")

-- In normal mode, as on a block selected in Logseq, Tab and Shift+Tab move the block with its
-- children, the cursor stays on the same text, and `u` undoes the move.
reset({ "- Apple", "- Pear", "\t- Asian" })
vim.api.nvim_win_set_cursor(0, { 2, 3 })
type_keys("<Tab>")
expect({ "- Apple", "\t- Pear", "\t\t- Asian" }, "normal-mode <Tab> on - Pear")
if vim.api.nvim_win_get_cursor(0)[2] ~= 4 then
  fail("normal-mode <Tab> left the cursor at column " .. vim.api.nvim_win_get_cursor(0)[2])
end
type_keys("<S-Tab>")
expect({ "- Apple", "- Pear", "\t- Asian" }, "normal-mode <S-Tab> on - Pear")
type_keys("<Tab>u")
expect({ "- Apple", "- Pear", "\t- Asian" }, "u after normal-mode <Tab>")
io.stdout:write("<Tab> and <S-Tab> in normal mode indent and outdent - Pear with its child\n")
-- `.` repeats the move on another block, a count repeats it, and one `u` undoes a count.
reset({ "- Apple", "\t- Kiwi", "- Pear", "- Plum" })
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("<Tab>")
vim.api.nvim_win_set_cursor(0, { 4, 0 })
type_keys(".")
expect({ "- Apple", "\t- Kiwi", "\t- Pear", "\t- Plum" }, ". after normal-mode <Tab>")
type_keys("2<Tab>")
expect({ "- Apple", "\t- Kiwi", "\t- Pear", "\t\t- Plum" }, "2<Tab> on - Plum under - Pear")
reset({ "- Apple", "\t- Kiwi", "\t\t- Gold", "\t\t\t- Plum" })
vim.api.nvim_win_set_cursor(0, { 4, 0 })
type_keys("2<S-Tab>")
expect({ "- Apple", "\t- Kiwi", "\t\t- Gold", "\t- Plum" }, "2<S-Tab> on - Plum")
type_keys("u")
expect({ "- Apple", "\t- Kiwi", "\t\t- Gold", "\t\t\t- Plum" }, "u after 2<S-Tab>")
io.stdout:write(". and a count repeat normal-mode <Tab> and <S-Tab>\n")
-- Tab and Shift+Tab run the server's lsg.indentBlocks, which reads :editor/logical-outdenting?
-- from logseq/config.edn: with it, Shift+Tab moves the block after its parent's other children.
local config_before = vim.fn.readfile("logseq/config.edn")
local logical = vim.deepcopy(config_before)
table.insert(logical, 2, " :editor/logical-outdenting? true")
vim.fn.writefile(logical, "logseq/config.edn")
local outdented = vim.wait(10000, function()
  reset({ "- Apple", "\t- Kiwi", "\t- Pear" })
  vim.api.nvim_win_set_cursor(0, { 2, 0 })
  type_keys("<S-Tab>")
  return vim.deep_equal(lines(), { "- Apple", "\t- Pear", "- Kiwi" })
end, 200)
if not outdented then
  fail("<S-Tab> with :editor/logical-outdenting? true left\n" .. table.concat(lines(), "\n"))
end
if vim.api.nvim_win_get_cursor(0)[1] ~= 3 then
  fail("logical <S-Tab> left the cursor on line " .. vim.api.nvim_win_get_cursor(0)[1])
end
vim.fn.writefile(config_before, "logseq/config.edn")
vim.wait(10000, function()
  reset({ "- Apple", "\t- Kiwi", "\t- Pear" })
  vim.api.nvim_win_set_cursor(0, { 2, 0 })
  type_keys("<S-Tab>")
  return vim.deep_equal(lines(), { "- Apple", "- Kiwi", "\t- Pear" })
end, 200)
io.stdout:write("<S-Tab> follows :editor/logical-outdenting? through lsg.indentBlocks\n")
-- On the page's properties, above the first block, <Tab> keeps Neovim's jump forward, and lsg maps
-- <C-i> to the jump forward.
reset({ "title:: Outline scratch", "", "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
vim.cmd("normal! m'")
vim.api.nvim_win_set_cursor(0, { 4, 0 })
type_keys("<C-o>")
if vim.fn.line(".") ~= 1 then
  fail("<C-o> went to line " .. vim.fn.line("."))
end
type_keys("<Tab>")
if vim.fn.line(".") ~= 4 then
  fail("<Tab> on the page's properties did not jump forward; the cursor is on line " .. vim.fn.line("."))
end
expect({ "title:: Outline scratch", "", "- Apple", "- Pear" }, "<Tab> on the page's properties")
if vim.fn.maparg("<C-i>", "n", false, true).rhs ~= "<C-i>" then
  fail("<C-i> is not Neovim's jump forward in a Logseq graph buffer")
end
io.stdout:write("<Tab> above the first block and <C-i> jump forward in the jumplist\n")

-- Alt+k moves a block with its children past the block before it.
reset({ "- Apple", "- Pear", "\t- Asian" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("<A-k>")
expect({ "- Pear", "\t- Asian", "- Apple" }, "<A-k> on - Pear")
type_keys("<A-j>")
expect({ "- Apple", "- Pear", "\t- Asian" }, "<A-j> on - Pear")
io.stdout:write("<A-k> and <A-j> move - Pear with its child\n")

-- In a code fence, Alt+j moves one line.
reset({ "- Code", "\t```", "\tone", "\ttwo", "\t```" })
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("<A-j>")
if lines()[3] ~= "\ttwo" or lines()[4] ~= "\tone" then
  fail("<A-j> in a code fence left\n" .. table.concat(lines(), "\n"))
end
io.stdout:write("<A-j> in a code fence moves one line\n")

-- `o` starts a new block at the same level.
reset({ "- Apple", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("oQuince<Esc>")
expect({ "- Apple", "\t- Pear", "\t- Quince" }, "o on - Pear")
io.stdout:write("o after - Pear writes a new block at its level\n")

-- `o` and Enter on a block with children start its first child, as Logseq's Enter does.
reset({ "- Apple", "-", "\t- Pear", "\t\t- Asian" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("oQuince<Esc>")
expect({ "- Apple", "-", "\t- Quince", "\t- Pear", "\t\t- Asian" }, "o on a block with children")
reset({ "- Apple", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>Quince<Esc>")
expect({ "- Apple", "\t- Quince", "\t- Pear" }, "Enter at the end of - Apple")
io.stdout:write("o and Enter on a block with children write its first child\n")
-- <C-d> right after `o` outdents the new first child to the block's level.
reset({ "- Apple", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<C-d><Esc>")
expect({ "- Apple", "- Quince", "\t- Pear" }, "<C-d> after o on - Apple")
-- `o` on a closed fold opens the new block after the fold, at the block's level.
reset({ "- Apple", "\t- Pear", "- Plum" })
vim.wo.foldmethod = "manual"
vim.cmd("1,2fold")
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<Esc>")
vim.cmd("normal! zE")
expect({ "- Apple", "\t- Pear", "- Quince", "- Plum" }, "o on a closed fold")
io.stdout:write("o on a closed fold writes a new block after it\n")
-- `o` on any line of a block with properties, and Enter at the end of its first line, open the new
-- block after the properties, so they stay on the block, as Logseq keeps them.
reset({ "- Apple", "  id:: 1234", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<Esc>")
expect({ "- Apple", "  id:: 1234", "\t- Quince", "\t- Pear" }, "o on - Apple with id::")
type_keys("u")
expect({ "- Apple", "  id:: 1234", "\t- Pear" }, "u after o on - Apple with id::")
reset({ "- Apple", "  id:: 1234", "  collapsed:: false", "- Plum" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("oQuince<Esc>")
expect({ "- Apple", "  id:: 1234", "  collapsed:: false", "- Quince", "- Plum" }, "o on the id:: line of - Apple")
reset({ "\t- Apple", "\t  id:: 1234" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>Quince<Esc>")
expect({ "\t- Apple", "\t  id:: 1234", "\t- Quince" }, "Enter at the end of - Apple with id::")
io.stdout:write("o and Enter on a block with properties write the new block after them\n")
-- `:Lsg task` writes a logbook under a block that moves to DOING. `o` and Enter open the new block
-- after the logbook's `:END:` line, not on the line after the clock.
local doing = { "- DOING Write", "  :LOGBOOK:", "  CLOCK: [2026-12-19 Sat 18:44:27]", "  :END:", "- Next" }
reset(doing)
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<Esc>")
expect({ "- DOING Write", "  :LOGBOOK:", "  CLOCK: [2026-12-19 Sat 18:44:27]", "  :END:", "- Quince", "- Next" }, "o on - DOING with a logbook")
reset(doing)
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>Quince<Esc>")
expect({ "- DOING Write", "  :LOGBOOK:", "  CLOCK: [2026-12-19 Sat 18:44:27]", "  :END:", "- Quince", "- Next" }, "Enter at the end of - DOING with a logbook")
io.stdout:write("o and Enter on a block with a logbook write the new block after it\n")
-- In the Journals view a journal's `#` title follows the last block of the journal before it. `o`
-- on that block's last line opens the new block above the title, not as a line of the block.
local view = { "# Dec 29th, 2026", "- Apple", "  more", "", "# Dec 28th, 2026", "- Plum" }
reset(view)
vim.api.nvim_win_set_cursor(0, { 3, 0 })
type_keys("oQuince<Esc>")
expect({ "# Dec 29th, 2026", "- Apple", "  more", "- Quince", "", "# Dec 28th, 2026", "- Plum" }, "o on the last line of - Apple before a title")
reset(view)
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("oQuince<Esc>")
expect({ "# Dec 29th, 2026", "- Apple", "  more", "- Quince", "", "# Dec 28th, 2026", "- Plum" }, "o on - Apple before a title")
io.stdout:write("o before a journal's title in the Journals view writes a new block\n")
-- Shift+Enter and Alt+Enter add a line to the block, aligned with its text.
reset({ "- Apple", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<S-CR>more<Esc>")
expect({ "- Apple", "  more", "\t- Pear" }, "<S-CR> at the end of - Apple")
reset({ "- Apple", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("A<M-CR>more<Esc>")
expect({ "- Apple", "\t- Pear", "\t  more" }, "<M-CR> at the end of \t- Pear")
reset({ "- Apple", "  more" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("A<S-CR>again<Esc>")
expect({ "- Apple", "  more", "  again" }, "<S-CR> on a continuation line")
reset({ "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>Quince<Esc>")
expect({ "- Apple", "- Quince", "- Pear" }, "Enter still starts a block")
reset({ "- Apple pie" })
vim.api.nvim_win_set_cursor(0, { 1, 6 })
type_keys("a<S-CR><Esc>")
expect({ "- Apple", "   pie" }, "<S-CR> in the middle of a line")
io.stdout:write("Shift+Enter and Alt+Enter add a line to the block\n")
-- `.` after `o` opens the new block after the properties of the block it runs on, a count opens
-- that many blocks, and `u` undoes each in one step.
reset({ "- Apple", "  id:: 1", "- Plum", "  id:: 2", "\t- Kid" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<Esc>")
vim.api.nvim_win_set_cursor(0, { 4, 0 })
type_keys(".")
expect({ "- Apple", "  id:: 1", "- Quince", "- Plum", "  id:: 2", "\t- Quince", "\t- Kid" }, ". on - Plum with id::")
type_keys("u")
expect({ "- Apple", "  id:: 1", "- Quince", "- Plum", "  id:: 2", "\t- Kid" }, "u after . on - Plum")
reset({ "- Apple", "  id:: 1", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("2oQuince<Esc>")
expect({ "- Apple", "  id:: 1", "\t- Quince", "\t- Quince", "\t- Pear" }, "2o on - Apple with id::")
type_keys("u")
expect({ "- Apple", "  id:: 1", "\t- Pear" }, "u after 2o on - Apple with id::")
reset({ "- Apple", "- Plum", "  id:: 2" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("oQuince<Esc>3G2.")
expect({ "- Apple", "- Quince", "- Plum", "  id:: 2", "- Quince", "- Quince" }, "2. on - Plum after o on - Apple")
io.stdout:write(". after o writes the new block after the properties of the block it runs on\n")
-- Enter inside the first line still splits the block, and Enter after a property adds a line to
-- the block.
reset({ "- Apple", "  id:: 1234" })
vim.api.nvim_win_set_cursor(0, { 1, 4 })
type_keys("i<CR><Esc>")
expect({ "- Ap", "- ple", "  id:: 1234" }, "Enter inside - Apple")
reset({ "- Apple", "  id:: 1234" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("A<CR>tags:: fruit<Esc>")
expect({ "- Apple", "  id:: 1234", "  tags:: fruit" }, "Enter at the end of id::")
-- A property typed on the page's first block becomes a page property, without its `- `, as
-- Logseq writes the first block when its first line holds `:: `.
reset({ "- Ada wrote the first program." })
type_keys("ggOtags:: [[Person]]<Esc>")
expect({ "tags:: [[Person]]", "- Ada wrote the first program." }, "gg O tags:: [[Person]]")
type_keys("u")
expect({ "- Ada wrote the first program." }, "u after gg O tags:: [[Person]]")
reset({ "-" })
type_keys("ggAalias:: Countess<Esc>")
expect({ "alias:: Countess" }, "alias:: typed on a lone -")
-- On a later block, or later in a block's text, `:: ` stays a block's text.
reset({ "- Ada", "- Babbage" })
type_keys("GOtype:: person<Esc>")
expect({ "- Ada", "- type:: person", "- Babbage" }, "O type:: on the second block")
reset({ "- Ada" })
type_keys("ggOwrite tags:: here<Esc>")
expect({ "- write tags:: here", "- Ada" }, "gg O with :: later in the text")
io.stdout:write("tags:: typed on the first block drops its - and becomes a page property\n")

-- A character typed after a lone `-` starts the block's text after a space, but inside a code
-- fence it follows the `-` as typed, as a YAML list item or a diff line needs.
reset({ "-" })
type_keys("ggAApple<Esc>")
expect({ "- Apple" }, "Apple typed on a lone -")
reset({ "- ```yaml", "  -", "  ```" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("Ax<Esc>")
expect({ "- ```yaml", "  -x", "  ```" }, "x typed after - inside a code fence")
io.stdout:write("a character typed after a lone - gets a space outside a code fence and none inside\n")

-- `=` leaves an empty block with children as it is.
reset({ "- Apple", "-", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("gg=G")
expect({ "- Apple", "-", "\t- Pear" }, "= over an empty block with children")

-- `gq` wraps a long block at spaces outside links.
reset({ "- one two three four five six seven [[a long page name]] eight nine ten eleven twelve" })
vim.bo.textwidth = 40
type_keys("gqq")
for _, line in ipairs(lines()) do
  if line:find("[[a long", 1, true) and not line:find("[[a long page name]]", 1, true) then
    fail("gq broke the link:\n" .. table.concat(lines(), "\n"))
  end
end
if #lines() < 2 or not lines()[2]:match("^  ") then
  fail("gq left\n" .. table.concat(lines(), "\n"))
end
io.stdout:write("gq wraps a long block and keeps [[a long page name]] on one line\n")
-- In document mode, Enter adds a line to the block and Shift+Enter starts a new block, as in
-- Logseq. In a code fence, Enter still types a plain new line.
require("lsg").config.document_mode = true
reset({ "- Apple pie", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>more<Esc>")
expect({ "- Apple pie", "  more", "- Pear" }, "Enter at the end of - Apple pie in document mode")
reset({ "- Apple pie", "\t- Pear" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("A<S-CR>Quince<Esc>")
expect({ "- Apple pie", "\t- Pear", "\t- Quince" }, "Shift+Enter at the end of \t- Pear in document mode")
reset({ "- Apple pie", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>more<S-CR>Quince<Esc>")
expect({ "- Apple pie", "  more", "- Quince", "- Pear" }, "Enter then Shift+Enter in document mode")
reset({ "- Apple pie" })
vim.api.nvim_win_set_cursor(0, { 1, 6 })
type_keys("a<CR><Esc>")
expect({ "- Apple", "   pie" }, "Enter in the middle of a line in document mode")
reset({ "- ```", "  one", "  ```" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("A<CR>two<Esc>")
expect({ "- ```", "  one", "  two", "  ```" }, "Enter in a code fence in document mode")
io.stdout:write("In document mode, Enter adds a line to the block and Shift+Enter starts a new block\n")
-- `:shortcut/doc-mode-enter-for-new-block? true` keeps Enter starting a new block.
local config = vim.fn.readfile("logseq/config.edn")
table.insert(config, 2, " :shortcut/doc-mode-enter-for-new-block? true")
vim.fn.writefile(config, "logseq/config.edn")
reset({ "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<CR>Quince<Esc>")
expect({ "- Apple", "- Quince", "- Pear" }, "Enter with :shortcut/doc-mode-enter-for-new-block? true")
reset({ "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 1, 0 })
type_keys("A<S-CR>more<Esc>")
expect({ "- Apple", "  more", "- Pear" }, "Shift+Enter with :shortcut/doc-mode-enter-for-new-block? true")
require("lsg").config.document_mode = false
io.stdout:write(":shortcut/doc-mode-enter-for-new-block? true keeps Enter starting a new block\n")
-- With no server to ask, Tab leaves the page as it is and says why.
local client = require("lsg.server").client(0)
local notices = {}
local notify = vim.notify
vim.notify = function(message)
  notices[#notices + 1] = message
end
vim.lsp.buf_detach_client(0, client.id)
reset({ "- Apple", "- Pear" })
vim.api.nvim_win_set_cursor(0, { 2, 0 })
type_keys("<Tab>")
vim.notify = notify
expect({ "- Apple", "- Pear" }, "<Tab> with no lsg lsp attached")
if not (notices[1] or ""):find("not attached", 1, true) then
  fail("<Tab> with no lsg lsp attached said " .. vim.inspect(notices))
end
-- In a code fence the key keeps its own meaning, with or without a server.
reset({ "- Code", "\t```", "\tone", "\t```" })
vim.api.nvim_win_set_cursor(0, { 3, 1 })
type_keys("i<Tab><Esc>")
expect({ "- Code", "\t```", "\t\tone", "\t```" }, "insert-mode <Tab> in a code fence with no lsg lsp attached")
vim.lsp.buf_attach_client(0, client.id)
io.stdout:write("<Tab> with no lsg lsp attached leaves the page and says why, and types a tab in a code fence\n")
vim.cmd("qall!")
