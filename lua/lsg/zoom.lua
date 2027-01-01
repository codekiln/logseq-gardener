-- Zoom a window into one block and its children, as Logseq 0.10.15 does when a person clicks a
-- block's bullet or presses `alt+right`, and out again to the parent block or the whole page, as
-- `alt+left` does.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1188-L1220
--
-- The window folds away the lines above and below the block, so every edit happens in the page's
-- own buffer and needs nothing written back. The fold above the block shows the page's title and
-- the block's parents, as Logseq's breadcrumb does. Inside the block, the server's folds work as
-- before, one level shallower.
local outline = require("lsg.outline")

local M = {}

local lsp_foldexpr = "v:lua.vim.lsp.foldexpr()"
M.foldexpr_option = "v:lua.require'lsg.zoom'.foldexpr()"
M.foldtext_option = "v:lua.require'lsg.zoom'.foldtext()"

local ns = vim.api.nvim_create_namespace("lsg.zoom")

-- Each zoomed window: the buffer it zoomed and the extmark on the zoomed block's first line.
local zoomed = {}

-- The zoom of `win`, when the window still shows the buffer it zoomed.
local function zoom_of(win)
  local zoom = zoomed[win]
  if zoom and vim.api.nvim_win_is_valid(win) and vim.api.nvim_win_get_buf(win) == zoom.buf then
    return zoom
  end
end

-- The block of `starts` that holds line `lnum`, as an index into `starts`, or nil above the first
-- block.
local function block_at(starts, lnum)
  local found
  for k, start in ipairs(starts) do
    if start.lnum > lnum then
      break
    end
    found = k
  end
  return found
end

-- The parent of block `k`: the closest block before it with less indent.
local function parent_of(starts, k)
  for i = k - 1, 1, -1 do
    if starts[i].width < starts[k].width then
      return i
    end
  end
end

-- The first and last line of the zoomed block in `win`, and the outline they come from, kept
-- until the buffer changes or the zoom moves.
local cache = {}

---@return integer?, integer?, table?
function M.range(win)
  local zoom = zoom_of(win)
  if not zoom then
    return
  end
  local buf = zoom.buf
  local mark = vim.api.nvim_buf_get_extmark_by_id(buf, ns, zoom.mark, {})
  local tick = vim.api.nvim_buf_get_changedtick(buf)
  local hit = cache[win]
  if hit and hit.tick == tick and hit.mark == zoom.mark then
    return hit.first, hit.last, hit
  end
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local starts = outline.outline(lines)
  local k = mark[1] and block_at(starts, mark[1] + 1)
  if not k then
    return
  end
  local first, last = outline.block_range(lines, starts, k)
  cache[win] = { tick = tick, mark = zoom.mark, first = first, last = last, k = k, starts = starts, lines = lines }
  return first, last, cache[win]
end

-- The fold level of `lnum` in a zoomed window: one fold for the lines above the block, one for
-- the block, one for the lines below it, and the server's folds inside the block, each as many
-- levels shallower as the block is deep.
function M.foldexpr(lnum)
  lnum = lnum or vim.v.lnum
  local win = vim.api.nvim_get_current_win()
  local first, last = M.range(win)
  if not first then
    return vim.lsp.foldexpr(lnum)
  end
  if lnum < first then
    return lnum == 1 and ">1" or "1"
  elseif lnum > last then
    return lnum == last + 1 and ">1" or "1"
  elseif lnum == first then
    return ">1"
  end
  -- The server's level at the block's first line counts the block's parents, plus the block's
  -- own fold when it has children.
  local root = vim.lsp.foldexpr(first)
  local depth = (tonumber(root:match("%d+")) or 0) - (root:match("^>") and 1 or 0)
  local level = vim.lsp.foldexpr(lnum)
  local marker, n = level:match("^([<>]?)(%d+)$")
  n = (tonumber(n) or 0) - depth
  if n < 1 then
    return "1"
  end
  return marker .. n
end

-- The text of a block's first line, without its bullet.
local function block_text(line)
  return vim.trim((line:gsub("^%s*%-%s?", "")))
end

-- The fold above the zoomed block shows the page's title and the block's parents, from the page
-- down, as Logseq's breadcrumb does. Other folds show what they show without the zoom.
function M.foldtext()
  local win = vim.api.nvim_get_current_win()
  local first, last, outline_of = M.range(win)
  local start = vim.v.foldstart
  if not first or (start >= first and start <= last) then
    return require("lsg.fold").text()
  end
  if start > last then
    return ""
  end
  local crumbs = {}
  local k = parent_of(outline_of.starts, outline_of.k)
  while k do
    table.insert(crumbs, 1, block_text(outline_of.lines[outline_of.starts[k].lnum]))
    k = parent_of(outline_of.starts, k)
  end
  -- When the page's first line is a block, render-markdown draws its bullet over the first
  -- character of the fold's text, so the breadcrumb starts after the bullet.
  local pad = (outline_of.lines[1]:match("^%s*%-%s") or ""):gsub("%S", " ")
  local chunks = { { pad .. require("lsg.title").page_title(zoomed[win].buf, outline_of.lines), "Title" } }
  for _, crumb in ipairs(crumbs) do
    chunks[#chunks + 1] = { " › ", "NonText" }
    chunks[#chunks + 1] = { crumb, "Comment" }
  end
  return chunks
end

-- The fold options window `win` should have: the zoom's while the window is zoomed, otherwise the
-- server's, or Tree-sitter's when the `fold` option is off.
function M.options(win)
  if zoom_of(win) then
    return M.foldexpr_option, M.foldtext_option
  end
  if not require("lsg").config.fold then
    return "v:lua.vim.treesitter.foldexpr()", vim.wo[win].foldtext
  end
  return lsp_foldexpr, require("lsg.fold").text_option
end

-- Set a window's fold options without the OptionSet event, which makes Neovim drop the server's
-- folds for the buffer.
local function set_fold_options(win)
  local expr, text = M.options(win)
  vim.api.nvim_win_call(win, function()
    if vim.wo.foldexpr ~= expr then
      vim.cmd("noautocmd setlocal foldexpr=" .. vim.fn.escape(expr, " \\|\""))
    end
    if vim.wo.foldtext ~= text then
      vim.cmd("noautocmd setlocal foldtext=" .. vim.fn.escape(text, " \\|\""))
    end
  end)
end

-- Close the folds above and below the zoomed block. A key such as `zR` opens them.
function M.close_outside(win)
  local first, last = M.range(win)
  if not first then
    return
  end
  vim.api.nvim_win_call(win, function()
    if first > 1 and vim.fn.foldclosed(1) == -1 then
      vim.cmd("1foldclose")
    end
    if last < vim.api.nvim_buf_line_count(0) and vim.fn.foldclosed(last + 1) == -1 then
      vim.cmd((last + 1) .. "foldclose")
    end
  end)
end

-- Build the window's folds again for the zoom as it is now: open every fold, close the blocks
-- that have `collapsed:: true` as the page opens them, and close the lines outside the zoom.
local function refold(win)
  set_fold_options(win)
  local view = vim.api.nvim_win_call(win, vim.fn.winsaveview)
  vim.api.nvim_win_call(win, function()
    vim.cmd("normal! zx")
  end)
  vim.lsp.foldclose("region", win)
  M.close_outside(win)
  -- Logseq shows the zoomed block's children even when the block writes `collapsed:: true`.
  local first = M.range(win)
  if first then
    vim.api.nvim_win_call(win, function()
      if vim.fn.foldclosed(first) == first then
        vim.cmd(first .. "foldopen")
      end
    end)
  end
  vim.api.nvim_win_call(win, function()
    vim.fn.winrestview(view)
  end)
end

-- Zoom `win` into the block that holds line `lnum`. Returns false when no block holds it.
local function zoom_at(win, lnum)
  local buf = vim.api.nvim_win_get_buf(win)
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local starts = outline.outline(lines)
  local k = block_at(starts, lnum)
  if not k then
    return false
  end
  local zoom = zoom_of(win)
  local mark = vim.api.nvim_buf_set_extmark(buf, ns, starts[k].lnum - 1, 0, { id = zoom and zoom.mark or nil })
  zoomed[win] = { buf = buf, mark = mark }
  cache[win] = nil
  refold(win)
  return true
end

-- Show the whole page in `win` again.
local function unzoom(win)
  local zoom = zoom_of(win)
  if zoom then
    vim.api.nvim_buf_del_extmark(zoom.buf, ns, zoom.mark)
  end
  zoomed[win] = nil
  cache[win] = nil
  refold(win)
end

-- Show only the block under the cursor and its children in the current window. In a zoomed
-- window this zooms into a child, as Logseq does.
function M.zoom_in()
  local win = vim.api.nvim_get_current_win()
  if not zoom_at(win, vim.api.nvim_win_get_cursor(win)[1]) then
    vim.notify("Lsg: the cursor is above the page's first block", vim.log.levels.WARN)
    return
  end
  require("lsg.live").zoom()
end

-- Zoom `win` into the block on line `lnum`, or out to the whole page when `lnum` is nil, as the
-- live view asks. The cursor stays where it is when the zoom shows it, and otherwise moves to
-- the zoomed block's first line.
---@param win integer
---@param lnum integer?
function M.zoom_to(win, lnum)
  if not lnum then
    if zoom_of(win) then
      unzoom(win)
    end
    return
  end
  if not zoom_at(win, lnum) then
    return
  end
  local first, last = M.range(win)
  local cursor = vim.api.nvim_win_get_cursor(win)[1]
  if first and (cursor < first or cursor > last) then
    vim.api.nvim_win_set_cursor(win, { first, 0 })
  end
end

-- Zoom out of the current window's block to its parent block, or to the whole page when the
-- block has no parent, as Logseq's `alt+left` does. The cursor stays where it is.
function M.zoom_out()
  local win = vim.api.nvim_get_current_win()
  local first, _, outline_of = M.range(win)
  if not first then
    zoomed[win] = nil
    vim.notify("Lsg: this window shows the whole page", vim.log.levels.INFO)
    return
  end
  local zoom = zoomed[win]
  local parent = parent_of(outline_of.starts, outline_of.k)
  if parent then
    vim.api.nvim_buf_set_extmark(zoom.buf, ns, outline_of.starts[parent].lnum - 1, 0, { id = zoom.mark })
    cache[win] = nil
    refold(win)
  else
    unzoom(win)
  end
  require("lsg.live").zoom()
end

-- Whether the fold at line `lnum` of `win` belongs to the zoom, so it says nothing about
-- `collapsed::`: the folds outside the zoomed block, and the zoomed block's own fold, which
-- Logseq keeps apart from the page's `collapsed::` while it zooms.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2774-L2836
function M.owns(win, lnum)
  local first, last = M.range(win)
  return first ~= nil and (lnum <= first or lnum > last)
end

return M
