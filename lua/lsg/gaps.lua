-- An empty line above each Logseq block, as Logseq's own view spaces its blocks apart. The plugin
-- draws each one as a virtual line, which the cursor skips and nothing writes to the file. Off by
-- default; `block_gaps = true` in `setup()` or the `lsg_block_gaps` switch turns it on.
local M = {}

M.ns = vim.api.nvim_create_namespace("lsg.gaps")

-- The module's own autocommands, so clearing them for a buffer leaves other modules' alone.
local group = vim.api.nvim_create_augroup("lsg.gaps", { clear = true })

-- The Logseq graph buffers the module draws in.
local buffers = {}

-- Each Logseq block's bullet: a line whose first text is the `-` bullet, outside a fenced code
-- block. Gives the 0-based row and byte column of each bullet, in order. Document mode hides these.
---@param lines string[]
---@return {row: integer, col: integer}[]
function M.bullets(lines)
  local bullets = {}
  local fence
  for i, line in ipairs(lines) do
    local indent, text = line:match("^(%s*)(.-)$")
    -- Inside a block, a fence follows the block's indent, such as `  ```lua`.
    local mark = text:match("^(```+)") or text:match("^(~~~+)")
    if fence then
      if mark and mark:sub(1, 1) == fence:sub(1, 1) and #mark >= #fence then
        fence = nil
      end
    elseif mark then
      fence = mark
    elseif text == "-" or text:match("^%- ") then
      bullets[#bullets + 1] = { row = i - 1, col = #indent }
      -- A block that starts with a fence on its bullet's line, such as `- ```lua`.
      fence = text:match("^%- (```+)") or text:match("^%- (~~~+)")
    end
  end
  return bullets
end

-- The rows that start a Logseq block, less the first line of the buffer, because Neovim shows a
-- line above it only after the window scrolls up, and a block under an empty line, which already
-- has its space.
---@param lines string[]
---@return integer[]
function M.rows(lines)
  local rows = {}
  for _, bullet in ipairs(M.bullets(lines)) do
    if bullet.row > 0 and lines[bullet.row]:match("%S") then
      rows[#rows + 1] = bullet.row
    end
  end
  return rows
end

-- Draw the gaps in a buffer, or clear them while the switch is off.
---@param buf integer
function M.draw(buf)
  if not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  vim.api.nvim_buf_clear_namespace(buf, M.ns, 0, -1)
  if not require("lsg").config.block_gaps then
    return
  end
  for _, row in ipairs(M.rows(vim.api.nvim_buf_get_lines(buf, 0, -1, false))) do
    vim.api.nvim_buf_set_extmark(buf, M.ns, row, 0, { virt_lines = { { { "", "Normal" } } }, virt_lines_above = true })
  end
end

-- Draw the gaps in a Logseq graph buffer, and again after each change to it.
---@param buf integer
function M.attach(buf)
  buffers[buf] = true
  vim.api.nvim_clear_autocmds({ group = group, buffer = buf })
  vim.api.nvim_create_autocmd({ "TextChanged", "TextChangedI", "TextChangedP" }, {
    group = group,
    buffer = buf,
    callback = function()
      if require("lsg").config.block_gaps then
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

-- Show or hide the gaps in every Logseq graph buffer.
---@param on boolean
function M.set(on)
  require("lsg").config.block_gaps = on
  for buf in pairs(buffers) do
    M.draw(buf)
  end
end

return M
