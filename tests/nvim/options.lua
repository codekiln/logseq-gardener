-- The plugin with changed options, on pages/Recipes.md of a copy of the LSP fixture garden:
-- `keys = { journal_today = "<localleader>J", task = false, link_next = false, link_previous = false }`, `fold = false`,
-- `inlay_hints = false`, `editing = false`, `strikethrough = false` and `stall_log = false`. Run by `mise run lsp:nvim-check`.
local function fail(message)
  io.stderr:write("error: " .. message .. "\n")
  vim.cmd("cquit 1")
end

local buf = vim.api.nvim_get_current_buf()
if not vim.wait(20000, function()
  return #vim.lsp.get_clients({ name = "logseq_gardener", bufnr = buf }) > 0
end, 50) then
  fail("no logseq_gardener client attached")
end
if vim.fn.maparg("\\J", "n", false, true).desc ~= "Logseq Today's journal" then
  fail("\\J is not today's journal")
end
if vim.fn.maparg("\\jj", "n") ~= "" or vim.fn.maparg("\\t", "n") ~= "" then
  fail("\\jj or \\t is still mapped")
end
for _, mode in ipairs({ "n", "x" }) do
  if vim.fn.maparg("]r", mode) ~= "" or vim.fn.maparg("[r", mode) ~= "" then
    fail("with link_next = false and link_previous = false, ]r or [r is still mapped in mode " .. mode)
  end
end
if vim.wo.foldexpr ~= "v:lua.vim.treesitter.foldexpr()" then
  fail("with fold = false, foldexpr is " .. vim.wo.foldexpr)
end
if vim.lsp.inlay_hint.is_enabled({ bufnr = buf }) then
  fail("with inlay_hints = false, inlay hints are on")
end
if vim.fn.maparg("<Tab>", "i", false, true).buffer == 1 then
  fail("with editing = false, the Logseq graph buffer maps <Tab> in insert mode")
end
vim.api.nvim_exec_autocmds("ModeChanged", { pattern = "n:i" })
if require("lsg.stall").running() then
  fail("with stall_log = false, the stall timer runs in insert mode")
end
local root = vim.fn.fnamemodify(debug.getinfo(1, "S").source:sub(2), ":h")
if dofile(root .. "/done_line.lua")(buf, fail) then
  fail("with strikethrough = false, a DONE block's first line has a line through it")
end
if vim.fn.synIDattr(vim.fn.synIDtrans(vim.fn.hlID("@lsp.mod.deprecated.rust")), "strikethrough") ~= "1" then
  fail("with strikethrough = false, Rust's deprecated tokens lost their line")
end
io.stdout:write("with strikethrough = false, a DONE block's first line has no line through it and Rust's deprecated tokens keep theirs\n")
io.stdout:write("with changed options, \\J opens today's journal, \\jj, \\t, ]r and [r are unmapped, folds come from Tree-sitter, inlay hints are off, <Tab> keeps its meaning and no stall timer runs\n")
vim.cmd("qall!")
