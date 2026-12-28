-- `\m` and `:Lsg move` on pages/Recipes.md of a copy of the LSP fixture garden: they move the block
-- under the cursor, or the selected blocks, with their children, to the end of another page, as
-- dragging a bullet onto another page does in Logseq. Run by `mise run lsp:nvim-check`.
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

local function lines(b)
  return vim.api.nvim_buf_get_lines(b, 0, -1, false)
end

local function row_of(text)
  for row, line in ipairs(lines(buf)) do
    if line:find(text, 1, true) then
      return row
    end
  end
  fail(("pages/Recipes.md holds no line with %q"):format(text))
end

-- `\m` types `:Lsg move ` on the command line; the page name and Enter finish it.
vim.api.nvim_win_set_cursor(0, { row_of("Peel four"), 3 })
vim.api.nvim_feedkeys(vim.keycode("\\mFruit<CR>"), "mtx", false)
-- The buffer of a page, by its file relative to the garden.
local function page_buf(file)
  for _, b in ipairs(vim.api.nvim_list_bufs()) do
    if vim.endswith(vim.api.nvim_buf_get_name(b), "/" .. file) then
      return b
    end
  end
  return -1
end
local fruit = -1
if not vim.wait(5000, function()
  fruit = page_buf("pages/Fruit.md")
  return fruit > 0 and vim.api.nvim_buf_is_loaded(fruit) and lines(fruit)[#lines(fruit)]:find("{{embed", 1, true) ~= nil
end, 20) then
  fail("\\m Fruit moved nothing to pages/Fruit.md")
end
local tail = vim.list_slice(lines(fruit), #lines(fruit) - 1)
if tail[1] ~= "- Peel four [[Malus]] from the cellar." or not tail[2]:match("^\t%- {{embed") then
  fail("pages/Fruit.md ends with " .. vim.inspect(tail))
end
if table.concat(lines(buf), "\n"):find("Peel four", 1, true) then
  fail("pages/Recipes.md still holds the moved block")
end
if not vim.api.nvim_get_current_line():find("Café", 1, true) then
  fail("after the move the cursor is on " .. vim.inspect(vim.api.nvim_get_current_line()) .. ", not the line after the block")
end
if not vim.bo[buf].modified or not vim.bo[fruit].modified then
  fail("the move saved a page; it should leave both for :wall")
end
say("\\m Fruit moves a block with its children to the end of pages/Fruit.md, leaving both pages unsaved")

-- In visual mode, `\m` moves each selected block to a new page.
vim.api.nvim_win_set_cursor(0, { row_of("- Pear tart"), 0 })
vim.api.nvim_feedkeys(vim.keycode("V" .. row_of("- Ideas") .. "G\\mKitchen/Later<CR>"), "mtx", false)
local later = "pages/Kitchen___Later.md"
if not vim.wait(5000, function()
  local b = page_buf(later)
  return b > 0 and vim.api.nvim_buf_is_loaded(b) and #lines(b) > 2
end, 20) then
  fail("\\m in visual mode made no pages/Kitchen___Later.md")
end
local moved = lines(page_buf(later))
if moved[1] ~= "- Pear tart" or not vim.list_contains(moved, "- Ideas") then
  fail("pages/Kitchen___Later.md holds " .. vim.inspect(moved))
end
local rest = table.concat(lines(buf), "\n")
if rest:find("Pear tart", 1, true) or rest:find("- Ideas", 1, true) then
  fail("pages/Recipes.md still holds a moved block: " .. rest)
end
say("\\m in visual mode moves the selected blocks to a new page")

vim.cmd("silent wall")
if vim.fn.readfile(later)[1] ~= "- Pear tart" then
  fail(":wall did not write pages/Kitchen___Later.md")
end
say(":wall saves the pages a move changed")

local completion = vim.fn.getcompletion("Lsg move Fr", "cmdline")
if not vim.list_contains(completion, "Fruit") then
  fail(":Lsg move Fr completes to " .. vim.inspect(completion))
end
say(":Lsg move completes page names")
vim.cmd("qall!")
