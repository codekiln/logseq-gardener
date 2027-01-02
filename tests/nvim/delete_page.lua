-- `\D` and `:Lsg delete` with the plugin's defaults, on a copy of the LSP fixture garden whose
-- `:favorites` holds `recipes`: Cancel keeps the page, a page with unsaved changes is refused
-- without a question, and Yes moves `pages/Recipes.md` to `logseq/.recycle/`, takes the page out
-- of the favorites, saves `logseq/config.edn` and deletes the buffer. Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()
local page = garden .. "/pages/Recipes.md"
local recycled = garden .. "/logseq/.recycle/pages_Recipes.md"

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
local bufnr = vim.api.nvim_get_current_buf()
local text = table.concat(vim.fn.readfile(page), "\n")

-- Runs `keys`, answers the question with `answer`, and returns the prompt and rows, or nil when
-- nothing was asked.
local function ask(keys, answer)
  local asked
  local select = vim.ui.select
  vim.ui.select = function(items, opts, on_choice)
    asked = { prompt = opts.prompt, items = items }
    on_choice(answer)
  end
  vim.api.nvim_feedkeys(vim.keycode(keys), "mx", false)
  vim.wait(500, function()
    return asked ~= nil
  end, 20)
  vim.ui.select = select
  return asked
end

local asked = ask(":Lsg delete<CR>", "Cancel")
if not asked then
  fail(":Lsg delete asked nothing")
end
if asked.prompt ~= "Are you sure you want to delete this page and its file?" or not vim.deep_equal(asked.items, { "Yes", "Cancel" }) then
  fail(":Lsg delete asked " .. vim.inspect(asked))
end
vim.wait(300) -- fixed-wait: checks that Cancel deletes nothing, and no event marks nothing happening
if vim.fn.filereadable(page) == 0 or not vim.api.nvim_buf_is_valid(bufnr) then
  fail("Cancel deleted the page")
end
say(":Lsg delete asked Logseq's question with Yes and Cancel, and Cancel kept pages/Recipes.md")

vim.api.nvim_buf_set_lines(bufnr, -1, -1, false, { "- unsaved" })
if ask("\\D", "Yes") then
  fail("\\D asked about a page with unsaved changes")
end
vim.wait(300) -- fixed-wait: checks that a refused delete moves nothing, and no event marks nothing happening
if vim.fn.filereadable(page) == 0 then
  fail("\\D deleted a page with unsaved changes")
end
vim.cmd("silent undo")
say("\\D refused pages/Recipes.md while it had unsaved changes")

if not ask("\\D", "Yes") then
  fail("\\D asked nothing")
end
if not vim.wait(10000, function()
  return vim.fn.filereadable(page) == 0 and not vim.api.nvim_buf_is_valid(bufnr)
end, 50) then
  fail(("Yes left the file (%d) or the buffer (%s)"):format(vim.fn.filereadable(page), tostring(vim.api.nvim_buf_is_valid(bufnr))))
end
if table.concat(vim.fn.readfile(recycled), "\n") ~= text then
  fail("logseq/.recycle/pages_Recipes.md does not hold the page's text")
end
local favorites
if not vim.wait(10000, function()
  favorites = table.concat(vim.fn.readfile(garden .. "/logseq/config.edn"), "\n"):match(":favorites (%b[])")
  return favorites == '["Fruit"]'
end, 50) then
  fail("the delete left :favorites as " .. tostring(favorites))
end
say('\\D and Yes moved pages/Recipes.md to logseq/.recycle/, deleted its buffer, saved :favorites ["Fruit"] and opened ' .. vim.fn.fnamemodify(vim.api.nvim_buf_get_name(0), ":t"))
vim.cmd("qall!")
