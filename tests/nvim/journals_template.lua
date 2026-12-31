-- The Journals view on a copy of the LSP fixture garden whose logseq/config.edn names the journal
-- template `Daily`, which writes `- Notes`: today's journal, which has no file, shows the template,
-- and `:w` after a line is added under it saves both. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local garden = vim.uv.fs_realpath(vim.fn.getcwd())
local today_file = garden .. "/journals/" .. os.date("%Y_%m_%d") .. ".md"
if vim.uv.fs_stat(today_file) then
  fail("the fixture garden already has today's journal")
end
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

vim.cmd("Lsg journals")
local view = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return vim.api.nvim_buf_get_lines(view, 1, 2, false)[1] == "- Notes"
end, 50) then
  fail((":Lsg journals showed %s"):format(vim.inspect(vim.api.nvim_buf_get_lines(view, 0, 4, false))))
end
if vim.bo[view].modified or vim.uv.fs_stat(today_file) then
  fail("showing today's template changed the view or wrote today's journal")
end
io.stdout:write(":Lsg journals showed today's template and wrote no file\n")

vim.api.nvim_buf_set_lines(view, 2, 2, false, { "  - Met Ana" })
vim.cmd("write")
if vim.bo[view].modified
  or not vim.deep_equal(vim.uv.fs_stat(today_file) and vim.fn.readfile(today_file), { "- Notes", "  - Met Ana" }) then
  fail((":w saved %s"):format(vim.inspect(vim.uv.fs_stat(today_file) and vim.fn.readfile(today_file))))
end
io.stdout:write(":w in the journals view saved today's template with the line added under it\n")
vim.cmd("qall!")
