-- `\R` and `:Lsg recent` with the plugin's defaults, on a copy of the LSP fixture garden: the
-- picker lists the pages opened most recently in the garden, newest first, by title, with the
-- pages of this session before the files Neovim remembers from earlier ones, and opens the page
-- picked. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()
local outside = vim.fn.fnamemodify(garden, ":h") .. "/outside"
vim.fn.mkdir(outside, "p")
vim.fn.writefile({ "# notes" }, outside .. "/notes.md")

-- Files remembered from earlier sessions: a namespace page, a file outside the garden, a journal,
-- the garden's config, a page whose file is gone, a page with a `title::`, and Recipes again.
vim.fn.writefile({ "title:: Multi Word Title", "", "- a page" }, garden .. "/pages/titled.md")
vim.v.oldfiles = {
  garden .. "/pages/Fruit___Apple.md",
  outside .. "/notes.md",
  garden .. "/journals/2026_01_02.md",
  garden .. "/logseq/config.edn",
  garden .. "/pages/Gone.md",
  garden .. "/pages/titled.md",
  garden .. "/pages/Recipes.md",
}

-- This session: Recipes is open; then Fruit, then Recipes again.
vim.cmd("edit pages/Fruit.md")
vim.cmd("edit pages/Recipes.md")

-- Runs `keys`, answers the picker with the row at `pick`, and returns the rows it offered.
local function recent(keys, pick)
  local offer
  local select = vim.ui.select
  vim.ui.select = function(items, opts, on_choice)
    offer = vim.tbl_map(opts.format_item, items)
    if opts.prompt ~= "Recent pages" then
      fail(keys .. " asked " .. tostring(opts.prompt))
    end
    on_choice(items[pick])
  end
  vim.api.nvim_feedkeys(vim.keycode(keys), "mx", false)
  vim.ui.select = select
  if not offer then
    fail(keys .. " offered no picker: " .. vim.fn.execute("messages"))
  end
  return offer
end

local want = { "Recipes", "Fruit", "Fruit/Apple", "2026-01-02", "Multi Word Title" }
local offer = recent(":Lsg recent<cr>", 3)
if not vim.deep_equal(offer, want) then
  fail(":Lsg recent offered " .. vim.inspect(offer) .. ", expected " .. vim.inspect(want))
end
if vim.api.nvim_buf_get_name(0) ~= vim.uv.fs_realpath(garden .. "/pages/Fruit___Apple.md") then
  fail(":Lsg recent and Fruit/Apple opened " .. vim.api.nvim_buf_get_name(0))
end
say(":Lsg recent listed " .. table.concat(offer, ", ") .. " and opened pages/Fruit___Apple.md")

-- The page just opened comes first; `\R` is the key in a page with `lsg lsp` attached.
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Fruit___Apple.md")
end
if vim.fn.maparg("\\R", "n", false, true).desc ~= "Logseq Recent pages" then
  fail("\\R is " .. vim.inspect(vim.fn.maparg("\\R", "n", false, true)))
end
offer = recent("\\R", 2)
if offer[1] ~= "Fruit/Apple" or offer[2] ~= "Recipes" then
  fail("\\R offered " .. vim.inspect(offer))
end
if vim.fs.basename(vim.api.nvim_buf_get_name(0)) ~= "Recipes.md" then
  fail("\\R and Recipes opened " .. vim.api.nvim_buf_get_name(0))
end

-- At most 15 pages, as Logseq's Recent list keeps.
for i = 1, 20 do
  vim.fn.writefile({ "- page " .. i }, ("%s/pages/Page %02d.md"):format(garden, i))
  vim.cmd(("edit %s"):format(vim.fn.fnameescape(("pages/Page %02d.md"):format(i))))
end
offer = recent(":Lsg recent<cr>", nil)
if #offer ~= 15 or offer[1] ~= "Page 20" then
  fail("after 20 more pages :Lsg recent offered " .. vim.inspect(offer))
end
say("\\R listed the page opened last first, opened the one picked, and lists at most 15 pages")
vim.cmd("qall!")
