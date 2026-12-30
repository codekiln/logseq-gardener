-- `<leader>u[` hides the `[[` and `]]` around page links, as Logseq's `mod+c mod+b` does, except on
-- the cursor's line, and writes nothing to the file. `:ui/show-brackets? false` in the graph's
-- `logseq/config.edn` hides them from the start. On a copy of the LSP fixture garden's
-- pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
vim.o.columns = 120
vim.o.lines = 60
vim.wo.conceallevel = 2
vim.wo.list = false
-- Neovim's Tree-sitter highlights for Markdown hide the inner `[` and `]` of `[[x]]`.
pcall(vim.treesitter.start, buf, "markdown")
local brackets = require("lsg.brackets")
local page = vim.api.nvim_buf_get_lines(buf, 0, -1, false)

local function concealed()
  local marks = {}
  for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, brackets.ns, 0, -1, { details = true })) do
    if mark[4].conceal == "" then
      marks[#marks + 1] = { mark[2] + 1, mark[3], mark[4].end_col }
    end
  end
  return marks
end

-- The text the screen shows for a buffer line, after a redraw.
local function screen_line(lnum)
  vim.cmd("redraw!")
  local pos = vim.fn.screenpos(0, lnum, 1)
  local cells = {}
  for col = 1, 100 do
    cells[#cells + 1] = vim.fn.screenstring(pos.row, col)
  end
  return vim.trim(table.concat(cells))
end

-- The links the plugin finds: not a tag, the target of a Markdown link or a link in code. Tags
-- come second.
local links, tags = {}, {}
local found, found_tags = brackets.links(page)
for _, link in ipairs(found) do
  links[#links + 1] = { link.row + 1, link.open, link.close }
end
for _, tag in ipairs(found_tags) do
  tags[#tags + 1] = { tag.row + 1, tag.open, tag.close }
end
local want = {
  { 1, 7, 17 }, { 6, 13, 20 }, { 8, 25, 38 }, { 11, 11, 23 }, { 12, 17, 32 }, { 12, 45, 57 }, { 14, 3, 17 },
}
if not vim.deep_equal(links, want) then
  fail("the links are " .. vim.inspect(links) .. ", expected " .. vim.inspect(want))
end
if not vim.deep_equal(tags, { { 3, 14, 26 } }) then
  fail("the tags are " .. vim.inspect(tags))
end
local nested, nested_tags =
  brackets.links({ "- [[a [[b]] c]] and ``x [[y]]`` and #[[t]] and [[z", "```", "[[w]]", "```" })
if not vim.deep_equal(nested, { { row = 0, open = 2, close = 13 } }) then
  fail("in the nested link line the links are " .. vim.inspect(nested))
end
if not vim.deep_equal(nested_tags, { { row = 0, open = 37, close = 40 } }) then
  fail("in the nested link line the tags are " .. vim.inspect(nested_tags))
end
say("the plugin finds each page link and tag, and leaves out Markdown link targets and code")

-- A tag's brackets are hidden whatever the setting, so `#[[multi word]]` shows as `#multi word`,
-- as in Logseq.
local tag_marks = { { 3, 14, 16 }, { 3, 26, 28 } }


-- Shown by default, as in Logseq, with the key in the Logseq graph buffer.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
if not screen_line(3):find("Apple cake #multi word #sweet", 1, true) then
  fail("with the defaults the screen shows line 3 as " .. screen_line(3))
end
vim.api.nvim_win_set_cursor(0, { 3, 0 })
if not vim.deep_equal(concealed(), tag_marks) or not screen_line(6):find("Peel four [[Malus]] from", 1, true) then
  fail("with the defaults the screen shows line 6 as " .. screen_line(6) .. " and hides " .. vim.inspect(concealed()))
end
local map = vim.fn.maparg(vim.keycode("<leader>u["), "n", false, true)
if map.buffer ~= 1 or map.desc ~= "Logseq Toggle Brackets Around Page Links" then
  fail("<leader>u[ is " .. vim.inspect(map))
end
say("the brackets show by default, Tree-sitter's hidden ones included, a tag shows without them, and <leader>u[ is set")

vim.api.nvim_feedkeys(vim.keycode("<leader>u["), "mx", false)
if require("lsg").config.show_brackets ~= false then
  fail("<leader>u[ did not hide the brackets")
end
local marks = vim.deepcopy(tag_marks)
for _, link in ipairs(want) do
  marks[#marks + 1] = { link[1], link[2], link[2] + 2 }
  marks[#marks + 1] = { link[1], link[3], link[3] + 2 }
end
-- In the order Neovim lists the marks: by line, then by column.
table.sort(marks, function(a, b)
  return a[1] < b[1] or (a[1] == b[1] and a[2] < b[2])
end)
if not vim.deep_equal(concealed(), marks) then
  fail("hidden brackets are " .. vim.inspect(concealed()) .. ", expected " .. vim.inspect(marks))
end
if not screen_line(6):find("Peel four Malus from", 1, true) then
  fail("the screen shows line 6 as " .. screen_line(6))
end
say("<leader>u[ hides the brackets around each page link")

-- The cursor's line shows its brackets, so the link can be edited as written.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
if not screen_line(6):find("Peel four [[Malus]] from", 1, true) then
  fail("with the cursor on line 6 the screen shows " .. screen_line(6))
end
say("the cursor's line shows its brackets")

-- A change to the page moves the marks.
vim.api.nvim_buf_set_lines(buf, -1, -1, false, { "- See [[Quince]]" })
vim.cmd("doautocmd TextChanged")
local last = #page + 1
local more = vim.list_extend(vim.deepcopy(marks), { { last, 6, 8 }, { last, 14, 16 } })
if not vim.deep_equal(concealed(), more) then
  fail("after a new block, hidden brackets are " .. vim.inspect(concealed()))
end
vim.api.nvim_buf_set_lines(buf, #page, -1, false, {})
vim.cmd("doautocmd TextChanged")
say("a new link hides its brackets as it is written")

-- Shown again: the brackets come back, and the file never changed.
vim.api.nvim_feedkeys(vim.keycode("<leader>u["), "mx", false)
if not vim.deep_equal(concealed(), tag_marks) or require("lsg").config.show_brackets ~= true then
  fail("a second <leader>u[ left brackets hidden: " .. vim.inspect(concealed()))
end
if not vim.deep_equal(vim.api.nvim_buf_get_lines(buf, 0, -1, false), page) then
  fail("hiding the brackets changed the page's lines")
end
say("a second <leader>u[ shows the brackets again, and the page's lines never changed")

-- `:ui/show-brackets? false` in the graph's config hides them while `show_brackets` is unset.
local config = vim.fn.getcwd() .. "/logseq/config.edn"
local edn = vim.fn.readfile(config)
edn[1] = edn[1]:gsub("^{", "{:ui/show-brackets? false\n ")
vim.fn.writefile(vim.split(table.concat(edn, "\n"), "\n"), config)
require("lsg").config.show_brackets = nil
brackets.attach(buf)
if not vim.deep_equal(concealed(), marks) then
  fail("with :ui/show-brackets? false, hidden brackets are " .. vim.inspect(concealed()))
end
vim.api.nvim_feedkeys(vim.keycode("<leader>u["), "mx", false)
if not vim.deep_equal(concealed(), tag_marks) then
  fail("<leader>u[ did not show the brackets the config hides")
end
say(":ui/show-brackets? false in config.edn hides the brackets, and <leader>u[ shows them")
vim.cmd("qall!")
