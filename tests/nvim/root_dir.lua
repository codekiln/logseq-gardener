-- Opening Markdown that has no file yet, on a copy of the LSP fixture garden: a new page starts
-- `lsg lsp`, and an unnamed Markdown buffer raises no error. After Neovim's working folder is
-- deleted, as when a worktree is removed, both kinds of buffer open with no error, and the
-- garden and Marksman root checks return nil. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local server = require("lsg.server")
local garden = vim.fn.getcwd()

-- Runs the Ex command and fails the check when it raises, as the `markdown` FileType did in Issue #1617.
local function run(command)
  local ok, err = pcall(vim.cmd, command)
  if not ok then
    fail(command .. " raised: " .. tostring(err))
  end
end

local function attached(buf)
  return vim.wait(20000, function()
    return #vim.lsp.get_clients({ name = server.name, bufnr = buf }) > 0
  end, 50)
end

-- A page whose file doesn't exist yet.
run("edit pages/Brand\\ New.md")
local new_page = vim.api.nvim_get_current_buf()
if vim.uv.fs_stat(vim.api.nvim_buf_get_name(new_page)) then
  fail("pages/Brand New.md exists before the check writes it")
end
if not attached(new_page) then
  fail("no logseq_gardener client attached to a new page with no file")
end

-- An unnamed Markdown buffer.
run("enew")
run("setfiletype markdown")

-- Neovim's working folder is deleted, so Neovim keeps a new buffer's name relative.
local gone = garden .. "/gone"
vim.fn.mkdir(gone, "p")
vim.cmd.cd(vim.fn.fnameescape(gone))
vim.fn.delete(gone, "d")
if vim.uv.cwd() ~= nil then
  fail("the working folder still exists after the check deleted it")
end

-- Neovim 0.12's own filetype detection also asserts here, so the check names the buffer and sets
-- its filetype itself, which runs only the plugin's code.
local relative = vim.api.nvim_create_buf(true, false)
vim.api.nvim_buf_set_name(relative, "pages/Other.md")
vim.api.nvim_set_current_buf(relative)
if vim.api.nvim_buf_get_name(relative) ~= "pages/Other.md" then
  fail("Neovim made the name absolute: " .. vim.api.nvim_buf_get_name(relative))
end
run("setfiletype markdown")
if server.garden_root(relative) ~= nil then
  fail("garden_root found a garden for a relative name with no working folder")
end
vim.api.nvim_set_current_buf(vim.api.nvim_create_buf(true, false))
run("setfiletype markdown")
if server.garden_root(0) ~= nil then
  fail("garden_root found a garden for an unnamed buffer with no working folder")
end

-- Marksman's root check, which the plugin sets when it keeps Marksman out of Logseq graphs.
require("lsg.exclude").marksman()
local ok, err = pcall(vim.lsp.config.marksman.root_dir, relative, function() end)
if not ok then
  fail("Marksman's root_dir raised: " .. tostring(err))
end

io.stdout:write("a new page attached lsg lsp, and buffers with no file or no working folder raised no error\n")
vim.cmd("qa!")
