-- lsg's switches in LazyVim with snacks.nvim, on pages/Recipes.md of a copy of the LSP fixture
-- garden: the toggle ids, their `<leader>u` keys, and snacks.nvim's Zen mode setting them while it
-- is open and putting them back when it closes. Run by `mise run nvim:lazyvim-check`.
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
  fail("no logseq_gardener client attached")
end

local function struck()
  local id = vim.fn.synIDtrans(vim.fn.hlID("@lsp.mod.deprecated.markdown"))
  return vim.fn.synIDattr(id, "strikethrough") == "1"
end
local function highlighted()
  return next(vim.api.nvim_get_hl(0, { name = "LsgHighlight", link = false })) ~= nil
end
local function lenses()
  return vim.lsp.codelens.is_enabled({ bufnr = buf })
end

for _, id in ipairs({ "lsg_block_gaps", "lsg_codelens", "lsg_highlight", "lsg_strikethrough" }) do
  if not Snacks.toggle.get(id) then
    fail("Snacks.toggle.get(" .. id .. ") is nil")
  end
end
say("Snacks.toggle.get finds lsg_block_gaps, lsg_codelens, lsg_highlight and lsg_strikethrough")

-- The keys sit beside LazyVim's `<leader>u` switches, in the Logseq graph buffer only.
for lhs, name in pairs({ ["<leader>uX"] = "Line Through Finished Tasks", ["<leader>uH"] = "Logseq Highlights" }) do
  local map = vim.fn.maparg(vim.keycode(lhs), "n", false, true)
  if map.buffer ~= 1 or map.desc ~= "Toggle " .. name then
    fail(lhs .. " is " .. vim.inspect(map))
  end
end
if not struck() or not highlighted() then
  fail("with the defaults, the line or the highlight is off")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uX"), "mx", false)
if struck() or require("lsg").config.strikethrough then
  fail("<leader>uX left the line through finished tasks")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uX"), "mx", false)
if not struck() then
  fail("a second <leader>uX did not bring the line back")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uH"), "mx", false)
if highlighted() then
  fail("<leader>uH left LsgHighlight defined: " .. vim.inspect(vim.api.nvim_get_hl(0, { name = "LsgHighlight" })))
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uH"), "mx", false)
local hl = vim.api.nvim_get_hl(0, { name = "LsgHighlight", link = false })
if hl.bg ~= 0xfef3ac or hl.fg ~= 0x262626 then
  fail("a second <leader>uH gave LsgHighlight " .. vim.inspect(hl))
end
say("<leader>uX and <leader>uH turn the line through finished tasks and Logseq's highlights off and on")

-- Document mode hides the bullets and turns off render-markdown.nvim's bullet icons in this buffer,
-- which would cover each block's first letter, and a second `<leader>uO` brings both back.
if not Snacks.toggle.get("lsg_document_mode") then
  fail("Snacks.toggle.get(lsg_document_mode) is nil")
end
local function markdown_bullets()
  return require("render-markdown.state").get_config(buf).bullet.enabled
end
local function hidden_bullets()
  return #vim.api.nvim_buf_get_extmarks(buf, require("lsg.document").ns, 0, -1, {})
end
if not markdown_bullets() or hidden_bullets() ~= 0 then
  fail("before <leader>uO, render-markdown's bullets are off or lsg hides bullets")
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uO"), "mx", false)
if markdown_bullets() or hidden_bullets() == 0 then
  fail(("after <leader>uO, render-markdown's bullets are %s and lsg hides %d bullets"):format(
    tostring(markdown_bullets()), hidden_bullets()))
end
vim.api.nvim_feedkeys(vim.keycode("<leader>uO"), "mx", false)
if not markdown_bullets() or hidden_bullets() ~= 0 then
  fail("a second <leader>uO left render-markdown's bullets off or bullets hidden")
end
say("<leader>uO hides the bullets with render-markdown's icons, and a second <leader>uO brings both back")

-- Each page link shows as Logseq draws it: with its brackets and no icon, and without the brackets
-- after `<leader>u[`. Line 6 is `\t- Peel four [[Malus]] from the cellar.` The plugin turns
-- render-markdown.nvim's page links off: render-markdown's text over the link made Neovim wrap the
-- line after the link, and gave a line that ends in a link an empty row.
if not Snacks.toggle.get("lsg_brackets") then
  fail("Snacks.toggle.get(lsg_brackets) is nil")
end
vim.o.columns = 120
vim.api.nvim_win_set_cursor(0, { 3, 0 })
local function screen_line(lnum)
  vim.cmd("redraw!")
  local pos = vim.fn.screenpos(0, lnum, 1)
  local cells = {}
  for col = 1, 100 do
    cells[#cells + 1] = vim.fn.screenstring(pos.row, col)
  end
  return table.concat(cells)
end
local function shows(text)
  return vim.wait(3000, function()
    vim.cmd("doautocmd CursorMoved")
    return screen_line(6):find(text, 1, true) ~= nil
  end, 100)
end
if not shows("Peel four [[Malus]] from the cellar.") then
  fail("with the defaults line 6 shows " .. screen_line(6))
end
if require("render-markdown.state").get_config(buf).link.wiki.enabled ~= false then
  fail("render-markdown's page links are on in the Logseq graph")
end
-- Line 1 is `type:: [[Category]]`, and line 14 is `\t- [[Fruit/Quince]] jam has no page yet.`
-- Each line takes one row when 'wrap' is off, so the row checks need it on, as LazyVim sets it for
-- Markdown.
if not vim.wo.wrap then
  fail("'wrap' is off in the Logseq graph buffer, so the row checks test nothing")
end
vim.o.columns = 60
for _, lnum in ipairs({ 1, 6, 14 }) do
  local rows = vim.api.nvim_win_text_height(0, { start_row = lnum - 1, end_row = lnum - 1 }).all
  if rows ~= 1 then
    fail(("at 60 columns line %d takes %d rows: %s"):format(lnum, rows, screen_line(lnum)))
  end
end
-- A Markdown link shows only its label, and its line takes the rows that the shown text needs.
-- Neovim before 0.13 wrapped a line as if the hidden address still took room, so this line, whose
-- shown text fits in 60 columns and whose full text doesn't, took two rows. The line stands in for
-- the empty line 2 while the check runs.
vim.api.nvim_buf_set_lines(buf, 1, 2, false, {
  "- Read [the guide](https://example.com/a/long/address/that/hides/behind/its/label.html) first.",
})
vim.api.nvim_win_set_cursor(0, { 3, 0 })
if not vim.wait(3000, function()
  vim.cmd("doautocmd CursorMoved")
  return screen_line(2):find("the guide", 1, true) ~= nil
end, 100) then
  fail("the Markdown link line shows " .. screen_line(2))
end
local link_rows = vim.api.nvim_win_text_height(0, { start_row = 1, end_row = 1 }).all
if link_rows ~= 1 then
  fail(("at 60 columns the Markdown link line takes %d rows: %s"):format(link_rows, screen_line(2)))
end
-- A block reference shows the block's first line after it as an inlay hint, and the line breaks at
-- the space before the hint when the hint doesn't fit in the row. With 'linebreak' on, Neovim won't
-- break a line between a word and a hint drawn right after it, so the plugin draws the hint after
-- the space. Before, this line broke at a `-` inside the uuid and left the first row short.
vim.api.nvim_buf_set_lines(buf, 1, 2, false, {
  "- Kept ((66f1a2b0-0000-4000-8000-000000000002)) and some more words.",
})
vim.api.nvim_win_set_cursor(0, { 3, 0 })
if not vim.wo.linebreak then
  fail("'linebreak' is off in the Logseq graph buffer, so the block reference check tests nothing")
end
local function screen_row(lnum, offset)
  vim.cmd("redraw!")
  local pos = vim.fn.screenpos(0, lnum, 1)
  local cells = {}
  for col = 1, vim.o.columns do
    cells[#cells + 1] = vim.fn.screenstring(pos.row + offset, col)
  end
  return table.concat(cells)
end
if not vim.wait(5000, function()
  return (screen_row(2, 0) .. screen_row(2, 1)):find("Store apart from", 1, true) ~= nil
end, 100) then
  fail("the block reference line shows no hint: " .. screen_row(2, 0) .. "|" .. screen_row(2, 1))
end
local first, second = screen_row(2, 0), screen_row(2, 1)
if not first:find("0002))", 1, true) or not vim.trim(second):find("^Store apart from") then
  fail(("at 60 columns the block reference line breaks inside the reference:\n%s|\n%s|"):format(first, second))
end
vim.api.nvim_buf_set_lines(buf, 1, 2, false, { "" })
say("a line with a block reference breaks at the space before the reference's hint")
vim.o.columns = 120
-- Line 3 is `- Apple cake #[[multi word]] #sweet`: a tag shows without its brackets, as in Logseq.
-- The cursor's line shows its text as written, so the cursor goes to line 6 for the check.
vim.api.nvim_win_set_cursor(0, { 6, 0 })
if not vim.wait(3000, function()
  vim.cmd("doautocmd CursorMoved")
  return screen_line(3):find("Apple cake #multi word #sweet", 1, true) ~= nil
end, 100) then
  fail("line 3 shows " .. screen_line(3))
end
vim.api.nvim_win_set_cursor(0, { 3, 0 })
vim.api.nvim_feedkeys(vim.keycode("<leader>u["), "mx", false)
if not shows("Peel four Malus from") then
  fail("after <leader>u[ line 6 shows " .. screen_line(6))
end
vim.api.nvim_feedkeys(vim.keycode("<leader>u["), "mx", false)
if not shows("Peel four [[Malus]] from") then
  fail("after a second <leader>u[ line 6 shows " .. screen_line(6))
end
say("page links show with their brackets and no icon on one row each, a tag without them, and <leader>u[ hides the brackets")

-- Zen sets each toggle in its table while it is open and puts each back when it closes.
if not lenses() then
  fail("code lenses are off before Zen")
end
local function gaps()
  return #vim.api.nvim_buf_get_extmarks(buf, require("lsg.gaps").ns, 0, -1, {}) > 0
end
if gaps() then
  fail("the space between blocks is on before Zen")
end
Snacks.zen({ toggles = { lsg_codelens = false, lsg_strikethrough = false, lsg_block_gaps = true } })
if vim.api.nvim_win_get_buf(0) ~= buf then
  fail("Zen shows another buffer")
end
if lenses() or struck() or not gaps() then
  fail(("inside Zen, code lenses are %s, the line is %s and the gaps are %s"):format(
    tostring(lenses()), tostring(struck()), tostring(gaps())))
end
vim.cmd("close")
vim.wait(1000, function()
  return lenses() and struck() and not gaps()
end, 20)
if not lenses() or not struck() or gaps() then
  fail(("after Zen, code lenses are %s, the line is %s and the gaps are %s"):format(
    tostring(lenses()), tostring(struck()), tostring(gaps())))
end
say("Zen with lsg_codelens = false, lsg_strikethrough = false and lsg_block_gaps = true sets all three, and closing it puts them back")
vim.cmd("qall!")
