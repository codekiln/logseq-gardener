-- `\F` and `:Lsg favorites` with the plugin's defaults, on a copy of the LSP fixture garden: the
-- picker's first row adds the page to `:favorites` in `logseq/config.edn` and saves the file, the
-- picker then lists the page and opens it, and `:Lsg favorites toggle` takes it out again. Run by
-- `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()
local config = garden .. "/logseq/config.edn"

local function edit(file)
  vim.cmd("edit " .. vim.fn.fnameescape(file))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. file)
  end
end

local function favorites_on_disk()
  return table.concat(vim.fn.readfile(config), "\n"):match(":favorites (%b[])")
end

-- Runs `keys`, answers the picker with the row at `pick`, and returns the rows it offered.
local function favorites(keys, pick)
  local offer
  local select = vim.ui.select
  vim.ui.select = function(items, opts, on_choice)
    offer = vim.tbl_map(opts.format_item, items)
    if opts.prompt ~= "Favorites" then
      fail(keys .. " asked " .. tostring(opts.prompt))
    end
    on_choice(items[pick])
  end
  vim.api.nvim_feedkeys(vim.keycode(keys), "mx", false)
  vim.wait(10000, function()
    return offer ~= nil
  end, 50)
  vim.ui.select = select
  if not offer then
    fail(keys .. " offered nothing")
  end
  return offer
end

edit("pages/Recipes.md")
local offer = favorites("\\F", 1)
if not vim.deep_equal(offer, { "☆ Add Recipes to favorites" }) then
  fail("\\F in Recipes offered " .. vim.inspect(offer))
end
if not vim.wait(10000, function()
  return favorites_on_disk() == '["Recipes"]'
end, 50) then
  fail("adding Recipes left :favorites as " .. tostring(favorites_on_disk()))
end
say('\\F in Recipes offered "☆ Add Recipes to favorites", and picking it saved :favorites ["Recipes"]')

edit("pages/Fruit___Apple.md")
offer = favorites("\\F", 2)
if not vim.deep_equal(offer, { "☆ Add Fruit/Apple to favorites", "Recipes" }) then
  fail("\\F in Fruit/Apple offered " .. vim.inspect(offer))
end
if not vim.wait(10000, function()
  return vim.api.nvim_buf_get_name(0) == garden .. "/pages/Recipes.md"
end, 50) then
  fail("picking Recipes opened " .. vim.api.nvim_buf_get_name(0))
end
say("\\F in Fruit/Apple offered " .. table.concat(offer, ", ") .. ", and Recipes opened pages/Recipes.md")

vim.cmd("Lsg favorites toggle")
if not vim.wait(10000, function()
  return favorites_on_disk() == "[]"
end, 50) then
  fail(":Lsg favorites toggle in Recipes left :favorites as " .. tostring(favorites_on_disk()))
end
say(":Lsg favorites toggle in Recipes took it out of :favorites")
vim.cmd("qall!")
