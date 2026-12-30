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
for lhs, name in pairs({ ["<leader>uX"] = "Line Through Finished Tasks", ["<leader>uH"] = "Highlights" }) do
  local map = vim.fn.maparg(vim.keycode(lhs), "n", false, true)
  if map.buffer ~= 1 or map.desc ~= "Logseq Toggle " .. name then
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
-- A block reference shows the block's first line in place of its id, as Logseq shows a reference
-- by the block's text: the plugin hides the `((uuid))` that the inlay hint follows, and the space
-- before it. The cursor's line shows the reference as written. With 'linebreak' on, the line wraps
-- at its words, and the hidden id leaves the row its columns.
vim.api.nvim_buf_set_lines(buf, 1, 2, false, {
  "- Kept ((66f1a2b0-0000-4000-8000-000000000002)) and some more words to wrap here.",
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
local function shown(lnum)
  return screen_row(lnum, 0) .. "|" .. screen_row(lnum, 1)
end
if not vim.wait(5000, function()
  return screen_row(2, 0):find("Kept Store apart from [[Fruit/Pear]]. and", 1, true) ~= nil
end, 100) then
  fail("the block reference line doesn't show the block's text in place of its id: " .. shown(2))
end
if shown(2):find("66f1a2b0", 1, true) then
  fail("the block reference line shows the id off the cursor's line: " .. shown(2))
end
vim.api.nvim_win_set_cursor(0, { 2, 0 })
if not shown(2):find("0002)) Store apart from", 1, true) then
  fail("the cursor's line doesn't show the block reference as written: " .. shown(2))
end
vim.api.nvim_win_set_cursor(0, { 3, 0 })
-- Line 15 refers to a block that is gone, so it has no hint and keeps its id, as in Logseq.
local hidden_on_15 = vim.api.nvim_buf_get_extmarks(buf, require("lsg.hints").ns, { 14, 0 }, { 14, -1 }, {})
if not vim.api.nvim_buf_get_lines(buf, 14, 15, false)[1]:find("dead))", 1, true) or #hidden_on_15 > 0 then
  fail("the broken reference on line 15 hides its id")
end
-- With inlay hints off there is no text to show, so the id shows again.
vim.lsp.inlay_hint.enable(false, { bufnr = buf })
if not vim.wait(3000, function()
  return shown(2):find("0002))", 1, true) ~= nil
end, 100) then
  fail("with inlay hints off the block reference line hides the id: " .. shown(2))
end
vim.lsp.inlay_hint.enable(true, { bufnr = buf })
if not vim.wait(5000, function()
  return screen_row(2, 0):find("Kept Store apart from", 1, true) ~= nil
end, 100) then
  fail("with inlay hints on again the block reference line shows: " .. shown(2))
end
vim.api.nvim_buf_set_lines(buf, 1, 2, false, { "" })
-- With a space before the reference, the space hides with it and the hint keeps its padding; with
-- none, only the reference hides and the hint loses its padding, so the text follows `x,`.
local scratch = vim.api.nvim_create_buf(false, true)
vim.api.nvim_buf_set_lines(scratch, 0, -1, false, {
  "see ((66f1a2b0-0000-4000-8000-000000000002))",
  "x,((66f1a2b0-0000-4000-8000-000000000002))",
})
local placed, ranges = require("lsg.hints").place({
  { position = { line = 0, character = 44 }, label = "a", paddingLeft = true },
  { position = { line = 1, character = 42 }, label = "b", paddingLeft = true },
}, scratch, "utf-16")
vim.api.nvim_buf_delete(scratch, { force = true })
if
  not placed[1].paddingLeft
  or placed[2].paddingLeft
  or #ranges ~= 2
  or ranges[1].start ~= 3
  or ranges[1].finish ~= 44
  or ranges[2].start ~= 2
then
  fail("place hides the wrong text: " .. vim.inspect({ placed, ranges }))
end
say("a block reference shows its block's text in place of its id, except on the cursor's line")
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
