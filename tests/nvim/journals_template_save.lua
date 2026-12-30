-- The Journals view on a copy of the LSP fixture garden whose logseq/config.edn names the journal
-- template `Daily`, which writes `- Notes`: deleting every line of today's template saves no file,
-- and `:w` with the template unchanged saves it, as Logseq writes today's journal with its template.
-- Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local garden = vim.uv.fs_realpath(vim.fn.getcwd())
local today_file = garden .. "/journals/" .. os.date("%Y_%m_%d") .. ".md"
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = 0 }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end

vim.cmd("Lsg journals")
local view = vim.api.nvim_get_current_buf()
local function shows_template()
  return vim.wait(20000, function()
    return vim.api.nvim_buf_get_lines(view, 1, 2, false)[1] == "- Notes" and not vim.bo[view].modified
  end, 50)
end
if not shows_template() then
  fail((":Lsg journals showed %s"):format(vim.inspect(vim.api.nvim_buf_get_lines(view, 0, 4, false))))
end

vim.api.nvim_buf_set_lines(view, 1, 2, false, {})
vim.cmd("write")
if vim.uv.fs_stat(today_file) then
  fail((":w after the template was deleted saved %s"):format(vim.inspect(vim.fn.readfile(today_file))))
end
io.stdout:write(":w after today's template was deleted saved no file\n")

-- The view draws again from the server, which still sends the template.
if not shows_template() then
  fail(("after :w the view showed %s"):format(vim.inspect(vim.api.nvim_buf_get_lines(view, 0, 4, false))))
end
vim.cmd("write")
if not vim.deep_equal(vim.uv.fs_stat(today_file) and vim.fn.readfile(today_file), { "- Notes" }) then
  fail((":w with the template unchanged saved %s"):format(vim.inspect(vim.uv.fs_stat(today_file) and vim.fn.readfile(today_file))))
end
io.stdout:write(":w with today's template unchanged saved it to today's journal\n")
vim.cmd("qall!")
