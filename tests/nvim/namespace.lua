-- `:Lsg hierarchy` and `:Lsg name` with the plugin's defaults, on a copy of the LSP fixture
-- garden: the picker offers a page's parent marked ↑ and the pages under it, walks a namespace
-- with no file without writing one, says so when a journal has nothing above or under it, and
-- `\yp` copies the page's full name. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

local garden = vim.fn.getcwd()

-- Opens `file` and waits for the client to attach.
local function edit(file)
  vim.cmd("edit " .. vim.fn.fnameescape(file))
  if not vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
  end, 50) then
    fail("no logseq_gardener client attached to " .. file)
  end
end

-- Runs `:Lsg hierarchy`, answers each picker in turn with the entry whose page is named by the
-- next of `picks`, and returns what each picker offered and its prompt.
local function hierarchy(picks)
  local offers = {}
  local select = vim.ui.select
  vim.ui.select = function(items, opts, on_choice)
    offers[#offers + 1] = { prompt = opts.prompt, items = vim.tbl_map(opts.format_item, items) }
    local want = picks[#offers]
    for _, item in ipairs(items) do
      if want and item.page.name == want then
        on_choice(item)
        return
      end
    end
    on_choice(nil)
  end
  vim.cmd("Lsg hierarchy")
  vim.wait(10000, function()
    return #offers >= #picks + (picks.more and 1 or 0)
  end, 50)
  vim.ui.select = select
  return offers
end

local function wait_for(file)
  local want = garden .. "/" .. file
  if not vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0) == want
  end, 50) then
    fail(("expected %s, the window shows %s"):format(want, vim.api.nvim_buf_get_name(0)))
  end
end

-- Go up a level.
edit("pages/Fruit___Apple.md")
local offers = hierarchy({ "Fruit" })
if #offers ~= 1 or offers[1].prompt ~= "Fruit/Apple" or offers[1].items[1] ~= "↑ Fruit" then
  fail(":Lsg hierarchy in Fruit/Apple offered " .. vim.inspect(offers))
end
wait_for("pages/Fruit.md")
say(":Lsg hierarchy in Fruit/Apple offered " .. table.concat(offers[1].items, ", ") .. " and ↑ Fruit opened pages/Fruit.md")

-- Go down through a namespace with no file.
local lemon = garden .. "/pages/Lemons.md"
vim.fn.writefile({ "- [[Fruit/Citrus/Lemon]] and [[Fruit/Citrus/Lime]]" }, lemon)
vim.cmd("edit " .. vim.fn.fnameescape(lemon))
vim.wait(1000)
edit("pages/Fruit.md")
offers = hierarchy({ "Fruit/Citrus", more = true })
if #offers ~= 2 then
  fail("picking Fruit/Citrus offered " .. vim.inspect(offers))
end
if not vim.tbl_contains(offers[1].items, "Fruit/Citrus (2 under) (no file)") then
  fail(":Lsg hierarchy in Fruit offered " .. vim.inspect(offers[1].items))
end
if not vim.deep_equal(offers[2].items, { "↑ Fruit", "Fruit/Citrus/Lemon (no file)", "Fruit/Citrus/Lime (no file)" }) then
  fail("picking Fruit/Citrus offered " .. vim.inspect(offers[2].items))
end
if vim.uv.fs_stat(garden .. "/pages/Fruit___Citrus.md") then
  fail("walking Fruit/Citrus wrote pages/Fruit___Citrus.md")
end
say("picking Fruit/Citrus offered " .. table.concat(offers[2].items, ", ") .. ", with no file written")

-- A journal.
edit("journals/2026_01_02.md")
local messages = {}
local notify = vim.notify
vim.notify = function(message)
  messages[#messages + 1] = message
end
vim.cmd("Lsg hierarchy")
vim.wait(10000, function()
  return #messages > 0
end, 50)
vim.notify = notify
if messages[1] ~= "No pages above or under this page" then
  fail(":Lsg hierarchy in a journal said " .. vim.inspect(messages))
end
say(":Lsg hierarchy in a journal said " .. messages[1])

-- Copy the page's full name.
edit("pages/Fruit___Apple.md")
vim.fn.setreg('"', "")
vim.api.nvim_feedkeys(vim.keycode("\\yp"), "mx", false)
if not vim.wait(10000, function()
  return vim.fn.getreg('"') == "Fruit/Apple"
end, 50) then
  fail("\\yp copied " .. vim.inspect(vim.fn.getreg('"')))
end
say("\\yp in pages/Fruit___Apple.md copied Fruit/Apple")
vim.cmd("qall!")
