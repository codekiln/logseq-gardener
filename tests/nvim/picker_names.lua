-- Page names in LazyVim's pickers, on pages/Recipes.md of a copy of the LSP fixture garden: `gr`
-- on a link lists each page that links it by its page name, a journal by its title and a page
-- whose `title::` differs from its file name by that title; the preview's title shows the file's
-- path; a file outside the garden keeps its path; and `<leader>uR` turns the names off and on.
-- Run by `mise run nvim:lazyvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local recipes = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = recipes }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

-- A page whose title differs from its file name, and a namespaced title too long for a narrow row.
local lemon = "pages/lemon-notes.md"
vim.fn.writefile({ "title:: Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market", "", "- Not quite a [[Fruit/Apple]]." }, lemon)
vim.cmd("edit " .. lemon)
vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50)
vim.cmd("buffer " .. recipes)

-- A row's text, as the picker draws it `width` columns wide.
local function row(picker, item, width)
  local text = {}
  for _, part in ipairs(picker.format(item, picker)) do
    if part.resolve then
      for _, inner in ipairs(part.resolve(width)) do
        text[#text + 1] = inner[1]
      end
    elseif not part.virtual then
      text[#text + 1] = part[1]
    end
  end
  return table.concat(text)
end

-- Presses `gr` on `[[Fruit/Apple]]` and waits for the picker to list every reference.
local function references()
  vim.api.nvim_win_set_cursor(0, { 1, 0 })
  vim.fn.search("Fruit/Apple")
  -- LazyVim maps `gr` in the buffer after the client attaches.
  vim.wait(20000, function()
    return vim.fn.maparg("gr", "n", false, true).buffer == 1
  end, 50)
  vim.api.nvim_feedkeys("gr", "x", false)
  local picker
  if not vim.wait(20000, function()
    picker = Snacks.picker.get({ source = "lsp_references" })[1]
    return picker ~= nil and not picker:is_active() and #picker:items() >= 4
  end, 50) then
    fail("gr opened no references picker with four items")
  end
  return picker
end

local picker = references()
local rows = {}
for _, item in ipairs(picker:items()) do
  rows[#rows + 1] = row(picker, item, 80)
end
local joined = table.concat(rows, "\n")
for _, want in ipairs({ "Recipes:", "Fruit:", "Jan 2nd, 2026:", "Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:" }) do
  if not joined:find(want, 1, true) then
    fail(("no row starts with %q:\n%s"):format(want, joined))
  end
end
if joined:find(".md", 1, true) then
  fail("a garden row still shows a file name:\n" .. joined)
end
say("gr lists each reference by its page name, journal title and title:: :\n" .. joined)

-- A narrow row keeps the end of a long name.
for _, item in ipairs(picker:items()) do
  local text = row(picker, item, 20)
  if text:find("Lemons", 1, true) then
    if not text:find("…/Notes on Lemons and Limes From the Market", 1, true) then
      fail(("a narrow row reads %q"):format(text))
    end
    say("a narrow row keeps the page's own name: " .. text)
  end
end

-- The preview's title shows the selected file's path.
if not vim.wait(5000, function()
  local title = picker.preview and picker.preview.title
  return type(title) == "string" and title:find("%.md$") ~= nil
end, 50) then
  fail(("the preview's title is %s"):format(vim.inspect(picker.preview and picker.preview.title)))
end
say("the preview's title shows the path: " .. picker.preview.title)

-- A file outside the garden keeps its path.
local outside = vim.fn.fnamemodify("../outside-notes.md", ":p")
vim.fn.writefile({ "- notes" }, outside)
local text = row(picker, { file = outside, pos = { 1, 0 }, text = "notes" }, 80)
if not text:find("outside-notes.md", 1, true) then
  fail(("a file outside the garden reads %q"):format(text))
end
say("a file outside the garden keeps its path: " .. text)

-- Typing filters the rows by the page name a row shows, and by the file's path as before. A
-- leading `'` asks snacks.nvim for an exact match, so no fuzzy match through other text counts.
local function filtered(pattern)
  -- Typing in the input runs the search; setting its text from a script needs `find` too.
  picker.input:set(pattern)
  picker:find()
  local found
  vim.wait(5000, function()
    if picker:is_active() then
      return false
    end
    found = {}
    for _, item in ipairs(picker:items()) do
      found[#found + 1] = row(picker, item, 80)
    end
    return #found < 4
  end, 50)
  return found or {}
end
for pattern, want in pairs({
  ["'Fruit/Citrus"] = "Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:",
  ["'Jan 2nd"] = "Jan 2nd, 2026:",
  ["'lemon-notes"] = "Fruit/Citrus/Lemon/Notes on Lemons and Limes From the Market:",
}) do
  local found = filtered(pattern)
  if #found ~= 1 or not found[1]:find(want, 1, true) then
    fail(("typing %q left these rows:\n%s"):format(pattern, table.concat(found, "\n")))
  end
  say(("typing %q leaves the row %s"):format(pattern, found[1]))
end
-- Copying a row, sorting and the quickfix list read the text the source gave, without the title.
for _, item in ipairs(picker:items()) do
  if item.text:find("Jan 2nd", 1, true) then
    fail(("after matching, a row's text holds its title: %q"):format(item.text))
  end
end
say("after matching, each row's text is the source's own")
picker:close()

-- `<leader>uR` turns the names off, and back on.
vim.api.nvim_feedkeys(vim.keycode("<Space>uR"), "x", false)
if require("lsg").config.picker_names then
  fail("<leader>uR left page names on")
end
picker = references()
local off = row(picker, picker:items()[1], 80)
if not off:find(".md", 1, true) then
  fail(("with page names off, a row reads %q"):format(off))
end
local hidden = filtered("'Jan 2nd")
if #hidden ~= 0 then
  fail("with page names off, typing a journal's title left these rows:\n" .. table.concat(hidden, "\n"))
end
say("with page names off, typing a journal's title leaves no row")
picker:close()
vim.api.nvim_feedkeys(vim.keycode("<Space>uR"), "x", false)
if not require("lsg").config.picker_names or not Snacks.toggle.get("lsg_picker_names") then
  fail("<leader>uR did not turn page names back on through Snacks.toggle lsg_picker_names")
end
say("<leader>uR turns page names off and on: " .. off)

vim.cmd("qa!")
