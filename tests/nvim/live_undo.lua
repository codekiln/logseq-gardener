-- The live view's `Mod+Z` sends `lsg/undo`, which the plugin answers by running `:undo`, or `:redo`
-- with `redo`, in the page's buffer and saying whether the buffer changed. On a copy of the LSP
-- fixture garden's pages/Recipes.md. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached to pages/Recipes.md")
end
local client = vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf })[1]
local handler = client.handlers["lsg/undo"]
if not handler then
  fail("the client has no lsg/undo handler")
end
local uri = vim.uri_from_bufnr(buf)
local function ask(redo)
  return handler(nil, { textDocument = { uri = uri }, redo = redo }, { client_id = client.id, method = "lsg/undo" })
end
local function first()
  return vim.api.nvim_buf_get_lines(buf, 0, 1, false)[1]
end

local before = first()
vim.api.nvim_buf_set_text(buf, 0, #before, 0, #before, { "!" })
-- End the undo step, as Neovim does between two edits the server sends.
vim.cmd("let &undolevels = &undolevels")

local answer = ask(false)
if not answer.applied or first() ~= before then
  fail(("undo answered %s and left %q, wanted %q"):format(vim.inspect(answer), first(), before))
end
answer = ask(true)
if not answer.applied or first() ~= before .. "!" then
  fail(("redo answered %s and left %q"):format(vim.inspect(answer), first()))
end
ask(false)
answer = ask(false)
if answer.applied or first() ~= before then
  fail(("undo with nothing to undo answered %s and left %q"):format(vim.inspect(answer), first()))
end
answer = handler(nil, { textDocument = { uri = vim.uri_from_fname("/no/such/page.md") } }, {})
if answer.applied then
  fail("undo in a buffer that is not loaded answered applied")
end
io.stdout:write("lsg/undo undid and redid the buffer's last change and answered applied = false with nothing to undo\n")
vim.cmd("qall!")
