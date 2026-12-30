-- Logseq's document mode, which hides the bullets so a page reads as prose. The plugin conceals
-- each block's `- `, so a block's first line lines up with the lines under it. The line under the
-- cursor shows its bullet, as a block in Logseq shows its bullet under the mouse, and a closed fold
-- keeps its bullet, as a collapsed block does in Logseq. Nothing is written to the file. Off by
-- default; `document_mode = true` in `setup()` or the `lsg_document_mode` switch turns it on.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.document")

-- The module's own autocommands, so clearing them for a buffer leaves other modules' alone.
local group = vim.api.nvim_create_augroup("lsg.document", { clear = true })

-- The Logseq graph buffers the module draws in, each with whether render-markdown.nvim drew its
-- bullets there before document mode turned them off, or nil while document mode has not.
local buffers = {}

-- Turn render-markdown.nvim's bullet icons off or back on in a buffer, where LazyVim's Markdown
-- extra draws them over each `-`. Over a concealed `-`, the icon would cover the block's first
-- letter. render-markdown.nvim keeps a copy of its settings for each buffer, so the change stays
-- in this buffer. Without render-markdown.nvim, this does nothing.
---@param buf integer
---@param show boolean
local function markdown_bullets(buf, show)
  local ok, state = pcall(require, "render-markdown.state")
  local config = ok and type(state.get_config) == "function" and state.get_config(buf)
  if type(config) ~= "table" or type(config.bullet) ~= "table" then
    return
  end
  local saved = buffers[buf]
  if show then
    if saved.markdown_bullets == nil then
      return
    end
    config.bullet.enabled = saved.markdown_bullets
    saved.markdown_bullets = nil
  else
    if config.bullet.enabled == false and saved.markdown_bullets ~= nil then
      return
    end
    if saved.markdown_bullets == nil then
      saved.markdown_bullets = config.bullet.enabled
    end
    config.bullet.enabled = false
  end
  pcall(function()
    require("render-markdown.api").render({ buf = buf })
  end)
end

-- Conceal the bullets in a buffer, or show them while the switch is off.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  local on = require("lsg").config.document_mode
  if buffers[buf] then
    markdown_bullets(buf, not on)
  end
  if not on then
    return
  end
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  for _, bullet in ipairs(require("lsg.gaps").bullets(lines)) do
    -- `- ` or, for an empty block, the `-` alone.
    local width = lines[bullet.row + 1]:sub(bullet.col + 2, bullet.col + 2) == " " and 2 or 1
    vim.api.nvim_buf_set_extmark(buf, M.ns, bullet.row, bullet.col, {
      end_col = bullet.col + width,
      conceal = "",
    })
  end
end

-- Conceal the bullets in a Logseq graph buffer, and again after each change to it.
---@param buf integer
function M.attach(buf)
  buffers[buf] = buffers[buf] or {}
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
  vim.api.nvim_create_autocmd({ "TextChanged", "TextChangedI", "TextChangedP" }, {
    group = group,
    buffer = buf,
    callback = function()
      if require("lsg").config.document_mode then
        M.draw(buf)
      end
    end,
  })
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = group,
    buffer = buf,
    callback = function()
      buffers[buf] = nil
      vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
    end,
  })
  M.draw(buf)
end

-- Turn document mode on or off in every Logseq graph buffer.
---@param on boolean
function M.set(on)
  require("lsg").config.document_mode = on
  for buf in pairs(buffers) do
    M.draw(buf)
  end
end

return M
