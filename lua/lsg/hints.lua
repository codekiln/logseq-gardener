-- How Neovim draws `lsg lsp`'s inlay hints: a block reference reads as its block's text, as in
-- Logseq, and a line with a hint wraps at its words.
--
-- The server places a hint right after what it describes, such as the first line of a block after
-- its `((uuid))`, set apart by a space before it. Logseq 0.10.15 draws a block reference as the
-- block's content (frontend/components/block.cljs, `block-reference`), so the plugin hides each
-- `((uuid))` that has a hint after it, and the space before it, with `conceal` extmarks. Neovim
-- shows concealed text on the cursor's line, so the id is there to edit, as Logseq shows a block's
-- raw text while you edit it. A reference with no hint, such as one to a block no file holds, keeps
-- its id, as Logseq shows the id of a block it can't find.
--
-- With 'linebreak' on, as LazyVim sets it, Neovim counts a hint as part of the word before it, so
-- it never breaks a line between the word and the hint. For any other hint that sits between a word
-- and a space, the plugin draws the hint after that space instead, with the space after the hint, so
-- Neovim can break the line at the space before the hint. A block reference's hint stays after the
-- hidden reference: drawn after a hidden space, Neovim broke the line before the hint even when the
-- hint fit in the row.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.hints")

-- A block reference that ends where a hint starts: `((`, a uuid and `))` at the end of the text
-- before the hint.
local REFERENCE = "%(%(%x%x%x%x%x%x%x%x%-%x%x%x%x%-%x%x%x%x%-%x%x%x%x%-%x%x%x%x%x%x%x%x%x%x%x%x%)%)$"

-- The buffers that have references hidden, so the marks go when inlay hints are turned off.
local hidden = {}

-- Place each hint, and find the block references to hide.
---@param hints lsp.InlayHint[]
---@param bufnr integer
---@param encoding string the client's position encoding
---@return lsp.InlayHint[] hints
---@return {row: integer, start: integer, finish: integer}[] ranges to hide, 0-based byte columns
function M.place(hints, bufnr, encoding)
  local lines = {}
  local ranges = {}
  for _, hint in ipairs(hints) do
    local row = hint.position.line
    if lines[row] == nil then
      lines[row] = vim.api.nvim_buf_get_lines(bufnr, row, row + 1, false)[1] or false
    end
    local line = lines[row]
    local ok, col = false, nil
    if line then
      ok, col = pcall(vim.str_byteindex, line, encoding, hint.position.character, false)
    end
    if ok and col > 0 then
      local before = line:sub(1, col)
      local start = before:find(REFERENCE)
      if start and not before:sub(1, start - 1):find("{{embed%s*$") then
        if before:sub(start - 1, start - 1):match("[ \t]") then
          start = start - 1
        else
          hint.paddingLeft = false
        end
        ranges[#ranges + 1] = { row = row, start = start - 1, finish = col }
      elseif line:sub(col, col):match("%S") and line:sub(col + 1, col + 1):match("[ \t]") then
        -- A space or a tab takes one unit in every encoding.
        hint.position = { line = row, character = hint.position.character + 1 }
        hint.paddingLeft = false
        hint.paddingRight = true
      end
    end
  end
  return hints, ranges
end

-- Hide the block references that have their text after them.
---@param bufnr integer
---@param ranges {row: integer, start: integer, finish: integer}[]
local function hide(bufnr, ranges)
  vim.api.nvim_buf_clear_namespace(bufnr, M.ns, 0, -1)
  for _, range in ipairs(ranges) do
    pcall(vim.api.nvim_buf_set_extmark, bufnr, M.ns, range.row, range.start, {
      end_col = range.finish,
      conceal = "",
    })
  end
  hidden[bufnr] = #ranges > 0 or nil
end

-- Neovim asks for no hints while they are off, so the handler can't clear the marks then. The
-- check runs when Neovim draws a window of a buffer that has references hidden.
vim.api.nvim_set_decoration_provider(M.ns, {
  on_win = function(_, _, buf)
    if hidden[buf] and not vim.lsp.inlay_hint.is_enabled({ bufnr = buf }) then
      hidden[buf] = nil
      vim.schedule(function()
        if vim.api.nvim_buf_is_valid(buf) and not vim.lsp.inlay_hint.is_enabled({ bufnr = buf }) then
          vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
        end
      end)
    end
    return false
  end,
})

-- When the server stops or the buffer goes, Neovim drops the hints, so the references show again.
local group = vim.api.nvim_create_augroup("lsg.hints", { clear = true })
vim.api.nvim_create_autocmd({ "LspDetach", "BufWipeout" }, {
  group = group,
  callback = function(args)
    if args.event == "LspDetach" then
      local client = vim.lsp.get_client_by_id(args.data.client_id)
      if not client or client.name ~= require("lsg.server").name then
        return
      end
    end
    hidden[args.buf] = nil
    if vim.api.nvim_buf_is_valid(args.buf) then
      vim.api.nvim_buf_clear_namespace(args.buf, M.ns, 0, -1)
    end
  end,
})

-- The `textDocument/inlayHint` handler: Neovim's own, given the hints in their places, and the
-- block references hidden behind their text.
---@type lsp.Handler
function M.handler(err, result, ctx, config)
  local client = vim.lsp.get_client_by_id(ctx.client_id)
  local bufnr = ctx.bufnr
  if not err and result and client and bufnr and vim.api.nvim_buf_is_loaded(bufnr) then
    local ranges
    result, ranges = M.place(result, bufnr, client.offset_encoding)
    -- Neovim drops an answer for an older version of the buffer, and so do the marks.
    if vim.lsp.util.buf_versions[bufnr] == ctx.version and vim.lsp.inlay_hint.is_enabled({ bufnr = bufnr }) then
      hide(bufnr, ranges)
    end
  end
  return vim.lsp.handlers["textDocument/inlayHint"](err, result, ctx, config)
end

return M
