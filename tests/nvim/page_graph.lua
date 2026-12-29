-- `\g` and `:Lsg graph` with the plugin's defaults, on a copy of the LSP fixture garden: the
-- picker offers the pages linked to and from a page, each marked with its direction, and opens
-- the one picked; `\G` adds the journals that link to the page. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()

local function edit(file)
  vim.cmd("edit " .. vim.fn.fnameescape(file))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. file)
  end
end

-- Runs `keys`, answers the picker with the entry whose page is `pick`, and returns its prompt
-- and the entries it offered.
local function graph(keys, pick)
  local offer
  local select = vim.ui.select
  vim.ui.select = function(items, opts, on_choice)
    offer = { prompt = opts.prompt, items = vim.tbl_map(opts.format_item, items) }
    for _, item in ipairs(items) do
      if item.name == pick then
        on_choice(item)
        return
      end
    end
    on_choice(nil)
  end
  vim.api.nvim_feedkeys(vim.keycode(keys), "mx", false)
  vim.wait(10000, function()
    return offer ~= nil
  end, 50)
  vim.ui.select = select
  if not offer then
    fail(keys .. " offered no pages")
  end
  return offer
end

edit("pages/Fruit___Apple.md")
local offer = graph("\\g", "Recipes")
local items = table.concat(offer.items, ", ")
if offer.prompt ~= "Fruit/Apple" or not vim.tbl_contains(offer.items, "← Recipes") or not vim.tbl_contains(offer.items, "↔ Fruit (tag)") then
  fail("\\g in Fruit/Apple offered " .. items .. " with prompt " .. tostring(offer.prompt))
end
for _, item in ipairs(offer.items) do
  if item:find("2026", 1, true) then
    fail("\\g offered a journal: " .. items)
  end
end
if not vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0) == garden .. "/pages/Recipes.md"
end, 50) then
  fail("picking Recipes opened " .. vim.api.nvim_buf_get_name(0))
end
say("\\g in Fruit/Apple offered " .. items .. ", and ← Recipes opened pages/Recipes.md")

edit("pages/Fruit___Apple.md")
offer = graph("\\G", nil)
local journal = false
for _, item in ipairs(offer.items) do
  journal = journal or item:find("^← .*2026") ~= nil
end
if not journal then
  fail("\\G in Fruit/Apple offered no journal: " .. table.concat(offer.items, ", "))
end
say("\\G in Fruit/Apple added the journals: " .. table.concat(offer.items, ", "))
vim.cmd("qall!")
