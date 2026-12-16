-- `:Lsg page` in a copy of the LSP fixture garden whose logseq/config.edn sets
-- `:lsg/url-safe-page-names true`: a new name that is not URL-safe asks which name to use,
-- and the choice opens. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local function say(message)
  io.stdout:write(message .. "\n")
end

if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
local garden = vim.fn.getcwd()

-- Answers each vim.ui.select with the item `pick` chooses, and records the items offered.
local offered
local function answer_with(pick)
  vim.ui.select = function(items, opts, on_choice)
    offered = { items = items, prompt = opts.prompt }
    on_choice(pick(items))
  end
end

-- Runs `:Lsg page name` and waits for the window to show `file` holding `-`.
local function expect(name, file)
  vim.cmd("Lsg page " .. name)
  local want = garden .. "/" .. file
  if not vim.wait(10000, function()
    return vim.api.nvim_buf_get_name(0) == want
      and vim.deep_equal(vim.api.nvim_buf_get_lines(0, 0, -1, false), { "-" })
  end, 50) then
    fail((":Lsg page %s showed %s holding %s, expected %s holding -"):format(
      name,
      vim.api.nvim_buf_get_name(0),
      vim.inspect(vim.api.nvim_buf_get_lines(0, 0, -1, false)),
      want
    ))
  end
  if vim.uv.fs_stat(want) then
    fail(":Lsg page " .. name .. " wrote " .. file)
  end
end

answer_with(function(items)
  return items[1]
end)
expect("Pear tart", "pages/Pear-tart.md")
if not vim.deep_equal(offered.items, { "Pear-tart", "Pear tart" }) then
  fail(":Lsg page Pear tart offered " .. vim.inspect(offered.items))
end
say(":Lsg page Pear tart offered Pear-tart and Pear tart, and the suggestion opened pages/Pear-tart.md holding -")

answer_with(function(items)
  return items[#items]
end)
expect("Plum jam", "pages/Plum jam.md")
say(":Lsg page Plum jam kept the typed name when asked, and opened pages/Plum jam.md")
vim.cmd("qall!")
