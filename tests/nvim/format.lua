-- Format on save with the plugin's defaults and no conform.nvim, on a copy of the LSP fixture garden.
-- The buffer sets `vim.b.autoformat = false`, as a config that turns off Markdown format on save
-- does, and the table still lines up. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local garden = vim.fn.getcwd()
local ragged = { "- Fruit", "\t- | Name | Colour |", "\t  |---|---|", "\t  | Apple | red |", "\t- after  " }
local aligned = {
  "- Fruit",
  "\t- | Name  | Colour |",
  "\t  | ----- | ------ |",
  "\t  | Apple | red    |",
  "\t- after  ",
}

local function attached(buf)
  return vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
  end, 50)
end

local function save(buf, lines)
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  vim.api.nvim_buf_call(buf, function()
    vim.cmd("silent write")
  end)
  return vim.fn.readfile(vim.api.nvim_buf_get_name(buf))
end

vim.cmd.edit(garden .. "/pages/Tables.md")
local buf = vim.api.nvim_get_current_buf()
if not attached(buf) then
  fail("no logseq_gardener client attached to pages/Tables.md")
end
vim.b[buf].autoformat = false

local saved = save(buf, ragged)
if not vim.deep_equal(saved, aligned) then
  fail("saving did not align the table: " .. vim.inspect(saved))
end
if not vim.deep_equal(save(buf, saved), aligned) then
  fail("saving an aligned table changed it")
end
io.stdout:write("saving pages/Tables.md with vim.b.autoformat = false aligned its table, and saving again changed nothing\n")

-- The switch's key turns format on save off.
local key = vim.fn.maparg("<leader>uP", "n", false, true)
if not key.callback then
  fail("<leader>uP is not mapped in a Logseq graph buffer")
end
key.callback()
if require("lsg").config.format then
  fail("<leader>uP left format on save on")
end
if not vim.deep_equal(save(buf, ragged), ragged) then
  fail("with format on save off, saving changed the table")
end
key.callback()
io.stdout:write("<leader>uP turned format on save off and on again\n")

-- A Markdown file outside the Logseq graph gets no lsg client and keeps its text.
local outside = vim.fn.fnamemodify(garden, ":h") .. "/outside.md"
vim.cmd.edit(outside)
local other = vim.api.nvim_get_current_buf()
if attached(other) then
  fail("a logseq_gardener client attached outside the graph")
end
if not vim.deep_equal(save(other, ragged), ragged) then
  fail("saving a Markdown file outside the graph changed it")
end
io.stdout:write("a Markdown file outside the graph was saved as typed\n")
vim.cmd("qall!")
