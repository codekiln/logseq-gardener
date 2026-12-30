-- Every keymap the plugin sets goes through `set`, which starts its description with `word`.
-- LazyVim names a plugin's keymaps this way, such as "Noice Last Message" and "Flash Treesitter",
-- so typing `logseq` in LazyVim's keymap picker (`<leader>sk`) lists every keymap lsg adds, and
-- the word matches the `logseq` group that which-key shows for `<localleader>`.
local M = {}

M.word = "Logseq"

-- `text` as the description of one of lsg's keymaps.
---@param text string
---@return string
function M.desc(text)
  return M.word .. " " .. text
end

-- `vim.keymap.set`, with `opts.desc` started with `word`.
---@param mode string|string[]
---@param lhs string
---@param rhs string|function
---@param opts table
function M.set(mode, lhs, rhs, opts)
  opts = vim.tbl_extend("force", {}, opts, { desc = M.desc(opts.desc) })
  vim.keymap.set(mode, lhs, rhs, opts)
end

return M
