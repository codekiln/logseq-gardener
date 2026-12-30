-- Logseq's outline editing in a Logseq graph buffer: new blocks from Enter, `o` and `O`; Tab and
-- Shift+Tab to indent and outdent a block with its children; Alt+j and Alt+k to move a block with
-- its children; and `gq` that wraps a long block without breaking a link.
local M = {}

local garden_root = require("lsg.server").garden_root

-- Split one block line into lines of at most `width` display columns. A break goes only at a
-- space outside brackets, parentheses, braces and inline code, so `[[page links]]`, `((block
-- refs))`, `{{macros}}` and `code` stay on one line, as Logseq needs. Continuation lines take
-- the block's indent and two spaces, as Logseq writes a block of several lines.
local function wrap_block_line(line, width)
  local indent, bullet, text = line:match("^(%s*)(%- )(.*)$")
  if not indent then
    indent, text = line:match("^(%s*)(.*)$")
    bullet = ""
  end
  local first = indent .. bullet
  local rest = indent .. (bullet ~= "" and "  " or "")
  local breaks, depth, in_code = {}, 0, false
  for i = 1, #text do
    local c = text:sub(i, i)
    if c == "`" then
      in_code = not in_code
    elseif not in_code then
      if c == "[" or c == "(" or c == "{" then
        depth = depth + 1
      elseif (c == "]" or c == ")" or c == "}") and depth > 0 then
        depth = depth - 1
      elseif c == " " and depth == 0 then
        breaks[#breaks + 1] = i
      end
    end
  end
  local lines, prefix, start, last_fit = {}, first, 1, nil
  for _, b in ipairs(breaks) do
    if vim.fn.strdisplaywidth(prefix .. text:sub(start, b - 1)) > width and last_fit and last_fit > start then
      lines[#lines + 1] = prefix .. text:sub(start, last_fit - 1)
      prefix, start = rest, last_fit + 1
    end
    last_fit = b
  end
  if last_fit and last_fit > start and vim.fn.strdisplaywidth(prefix .. text:sub(start)) > width then
    lines[#lines + 1] = prefix .. text:sub(start, last_fit - 1)
    prefix, start = rest, last_fit + 1
  end
  lines[#lines + 1] = prefix .. text:sub(start)
  return lines
end

-- `gq` in a Logseq graph buffer. LazyVim's `formatexpr` sends `gq` to prettier, which writes `* `
-- for each `- ` and joins nested blocks into one line. Vim's own formatter joins property
-- lines and code into the text. This one wraps each long line in the range and joins none, and
-- leaves property lines, code blocks, `#+BEGIN_…` blocks, headings and tables as they are.
-- Insert mode keeps Vim's own wrapping, which runs only when `textwidth` is set.
function M.formatexpr()
  if vim.fn.mode():match("^[iR]") then
    return 1
  end
  local first, last = vim.v.lnum, vim.v.lnum + vim.v.count - 1
  local width = vim.bo.textwidth > 0 and vim.bo.textwidth or math.min(79, vim.o.columns - 1)
  local lines = vim.api.nvim_buf_get_lines(0, 0, last, false)
  local skip, fenced = {}, false
  for i, line in ipairs(lines) do
    local body = line:gsub("^%s*", ""):gsub("^%- ", "")
    if body:match("^```") or body:match("^~~~") then
      skip[i], fenced = true, not fenced
    elseif body:match("^#%+BEGIN_") or body:match("^#%+begin_") then
      skip[i], fenced = true, true
    elseif body:match("^#%+END_") or body:match("^#%+end_") then
      skip[i], fenced = true, false
    else
      skip[i] = fenced
        or body:match("^[^%s:]+:: ") ~= nil
        or body:match("^[^%s:]+::$") ~= nil
        or body:match("^#+ ") ~= nil
        or body:match("^|") ~= nil
    end
  end
  for i = last, first, -1 do
    if not skip[i] and vim.fn.strdisplaywidth(lines[i]) > width then
      vim.api.nvim_buf_set_lines(0, i - 1, i, false, wrap_block_line(lines[i], width))
    end
  end
  return 0
end


-- The first line of each block in `lines`, with its indent, and for each line whether it sits
-- inside a code fence. A `- ` line inside a fence starts no block.
local function outline(lines)
  local starts, in_code, fenced = {}, {}, false
  for i, line in ipairs(lines) do
    in_code[i] = fenced
    local indent = line:match("^(%s*)%- ") or line:match("^(%s*)%-$")
    if indent and not fenced then
      starts[#starts + 1] = { lnum = i, width = #indent }
    end
    local body = line:gsub("^%s*", ""):gsub("^%- ", "")
    if body:match("^```") or body:match("^~~~") then
      fenced = not fenced
    end
  end
  return starts, in_code
end

-- Whether `<key> true` is set in the Logseq graph's `logseq/config.edn`, where `key` is a Lua
-- pattern for the setting's name, such as `":editor/logical%-outdenting%?"`.
local function config_true(root, key)
  local ok, lines = pcall(vim.fn.readfile, (root or "") .. "/logseq/config.edn")
  if not root or not ok then
    return false
  end
  for _, line in ipairs(lines) do
    if line:gsub(";.*$", ""):match(key .. "%s+true") then
      return true
    end
  end
  return false
end

-- Whether `:editor/logical-outdenting? true` is set in the Logseq graph's `logseq/config.edn`.
local function logical_outdenting(root)
  return config_true(root, ":editor/logical%-outdenting%?")
end

-- Whether Enter adds a line to the block and Shift+Enter starts a new block, as in Logseq's
-- document mode, unless `:shortcut/doc-mode-enter-for-new-block? true` keeps Enter starting a block.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L714-L717
local function enter_adds_line(buf)
  return require("lsg").config.document_mode == true
    and not config_true(garden_root(buf), ":shortcut/doc%-mode%-enter%-for%-new%-block%?")
end

-- Move the block at line `top`, with its children, one level in or out, as Logseq 0.10.15's
-- `indent-outdent-blocks` does. With `bottom`, the move takes as well each following block at
-- the same level whose first line is at or above `bottom`, as Logseq indents and outdents
-- several selected blocks. `top` defaults to the cursor's line, and the cursor stays on the
-- same text. Returns false when `top` is in no block or in a code fence, so the key keeps its
-- own meaning there, and otherwise true and the number of lines the blocks moved by.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853
local function indent_outdent_block(indent, top, bottom)
  local buf = 0
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  top = top or row
  bottom = bottom or top
  local starts, in_code = outline(lines)
  local k
  for i, start in ipairs(starts) do
    if start.lnum <= top then
      k = i
    end
  end
  if not k or in_code[top] then
    return false
  end
  local block = starts[k]
  -- The last block that moves: the last block at the same level, under the same parent, whose
  -- first line is at or above `bottom`.
  local kk = k
  for i = k + 1, #starts do
    if starts[i].width < block.width or starts[i].lnum > bottom then
      break
    end
    if starts[i].width == block.width then
      kk = i
    end
  end
  local last = #lines
  for i = kk + 1, #starts do
    if starts[i].width <= block.width then
      last = starts[i].lnum - 1
      break
    end
  end
  local unit = vim.bo[buf].expandtab and string.rep(" ", vim.fn.shiftwidth()) or "\t"
  -- The block above at the same level, and the parent block.
  local sibling, parent
  for i = k - 1, 1, -1 do
    if not sibling and starts[i].width == block.width then
      sibling = i
    end
    if starts[i].width < block.width then
      parent = i
      break
    end
  end
  local moved = {}
  for i = block.lnum, last do
    local line = lines[i]
    if indent then
      line = line == "" and line or unit .. line
    elseif line:sub(1, #unit) == unit then
      line = line:sub(#unit + 1)
    else
      line = (line:gsub("^\t", "", 1))
    end
    moved[#moved + 1] = line
  end
  local shift = 0
  if row >= block.lnum and row <= last then
    shift = #moved[row - block.lnum + 1] - #lines[row]
  end

  if indent then
    -- Logseq indents a block only under the block above it at the same level, as that
    -- block's last child, and expands that block, which removes its `collapsed:: true` line.
    if not sibling then
      return true, 0
    end
    local collapsed
    for i = starts[sibling].lnum + 1, starts[sibling + 1].lnum - 1 do
      if lines[i]:match("^%s*collapsed::%s*true%s*$") then
        collapsed = i
        break
      end
    end
    if collapsed then
      local new = vim.list_slice(lines, collapsed + 1, block.lnum - 1)
      vim.list_extend(new, moved)
      vim.api.nvim_buf_set_lines(buf, collapsed - 1, last, false, new)
      vim.api.nvim_win_set_cursor(0, { row - 1, math.max(col + shift, 0) })
      return true, -1
    end
    vim.api.nvim_buf_set_lines(buf, block.lnum - 1, last, false, moved)
    vim.api.nvim_win_set_cursor(0, { row, math.max(col + shift, 0) })
    return true, 0
  end

  -- Logseq outdents only a block that has a parent block.
  if not parent then
    return true, 0
  end
  if not logical_outdenting(garden_root(buf)) then
    -- Direct outdenting, Logseq's default: the block keeps its place, so the blocks after it
    -- under the same parent become its children.
    vim.api.nvim_buf_set_lines(buf, block.lnum - 1, last, false, moved)
    vim.api.nvim_win_set_cursor(0, { row, math.max(col + shift, 0) })
    return true, 0
  end
  -- Logical outdenting: the block moves after its parent's other children.
  local parent_last = #lines
  for i = parent + 1, #starts do
    if starts[i].width <= starts[parent].width then
      parent_last = starts[i].lnum - 1
      break
    end
  end
  local new = vim.list_slice(lines, last + 1, parent_last)
  vim.list_extend(new, moved)
  vim.api.nvim_buf_set_lines(buf, block.lnum - 1, parent_last, false, new)
  vim.api.nvim_win_set_cursor(0, { row + (parent_last - last), math.max(col + shift, 0) })
  return true, parent_last - last
end

-- The first and last line of block `k` of `starts`, children included. Blank lines after the
-- block stay out of it.
local function block_range(lines, starts, k)
  local last = #lines
  for i = k + 1, #starts do
    if starts[i].width <= starts[k].width then
      last = starts[i].lnum - 1
      break
    end
  end
  while last > starts[k].lnum and lines[last] == "" do
    last = last - 1
  end
  return starts[k].lnum, last
end

-- After `diO` deletes a block's own lines, its children take its place: each line of the
-- children's lines, from `first` to `last`, loses `width` characters of indent, so the first
-- child sits at the deleted block's level. Joined to the delete's undo step, so one `u` brings
-- back the block and the children's indent together.
local function promote_children(buf, child, first, last, width)
  if vim.api.nvim_buf_get_lines(buf, first - 1, first, false)[1] ~= child then
    return
  end
  local lines = vim.api.nvim_buf_get_lines(buf, first - 1, last, false)
  for i, line in ipairs(lines) do
    local indent = #line:match("^%s*")
    lines[i] = line:sub(math.min(indent, width) + 1)
  end
  pcall(vim.cmd, "undojoin")
  vim.api.nvim_buf_set_lines(buf, first - 1, last, false, lines)
end

-- Select the Logseq block under the cursor linewise, as Logseq's Shift+Up and Shift+Down select
-- whole blocks: for `aO`, the block with its children, and with a count the blocks after it at
-- the same level as well, as `3dd` takes three lines; for `iO`, the block alone, its first line
-- with its property and other lines down to its first child. Blank lines after the block stay out.
-- A `d` of the block alone moves its children up one level into its place, so the outline keeps
-- each child one level below its parent. On a line above the first block, end the operator or
-- the visual mode and say so, as Neovim's own `i(` does outside parentheses.
---@param around boolean
function M.select_block(around)
  local count = vim.v.count1
  local deleting = vim.v.operator == "d" and vim.api.nvim_get_mode().mode:match("^no") ~= nil
  local buf = vim.api.nvim_get_current_buf()
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local starts = outline(lines)
  local row = vim.api.nvim_win_get_cursor(0)[1]
  local k
  for i, start in ipairs(starts) do
    if start.lnum > row then
      break
    end
    k = i
  end
  local first, last
  if k then
    first, last = block_range(lines, starts, k)
  end
  if not k or row > last then
    vim.notify("No Logseq block under the cursor", vim.log.levels.INFO)
    vim.cmd("normal! \27")
    return
  end
  local children
  if around then
    local j = k
    for _ = 2, count do
      -- The next block after this one's children, when it is a sibling.
      local next_k
      for i = j + 1, #starts do
        if starts[i].lnum > last then
          next_k = i
          break
        end
      end
      if not next_k or starts[next_k].width ~= starts[k].width then
        break
      end
      j = next_k
      last = select(2, block_range(lines, starts, j))
    end
  elseif starts[k + 1] and starts[k + 1].lnum <= last then
    children = { first = starts[k + 1].lnum, last = last, width = starts[k + 1].width - starts[k].width }
    last = children.first - 1
    while last > first and lines[last] == "" do
      last = last - 1
    end
  end
  if vim.api.nvim_get_mode().mode:match("^[vV\22]") then
    vim.cmd("normal! \27")
  end
  vim.api.nvim_win_set_cursor(0, { first, 0 })
  vim.cmd("normal! V")
  vim.api.nvim_win_set_cursor(0, { last, 0 })
  if deleting and children then
    -- The delete runs after this function returns and moves the children's lines up by the
    -- deleted lines. A delete that didn't happen leaves another line there, and nothing changes.
    local deleted = last - first + 1
    local child = lines[children.first]
    vim.schedule(function()
      promote_children(buf, child, children.first - deleted, children.last - deleted, children.width)
    end)
  end
end

-- Move the block at line `top`, with its children, above the block before it or below the
-- block after it, as Logseq 0.10.15's `move-blocks-up-down` does. With `bottom`, the move
-- takes as well each following block at the same level whose first line is at or above
-- `bottom`, as Logseq moves several selected blocks. The blocks keep their level: a first
-- child moving up goes to the end of its parent's previous sibling's children, and a last
-- child moving down goes to the start of its parent's next sibling's children. `top` defaults
-- to the cursor's line, and the cursor moves with the blocks. Returns the number of lines the
-- blocks moved by and the last line they end on, or nil when `top` is in no block or in a code
-- fence, so the key keeps its own meaning.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L799
local function move_block(up, top, bottom)
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  top = top or row
  bottom = bottom or top
  local starts, in_code = outline(lines)
  local k
  for i, start in ipairs(starts) do
    if start.lnum <= top then
      k = i
    end
  end
  if not k or in_code[top] then
    return nil
  end
  local width = starts[k].width
  -- The last block that moves: the last block at the same level, under the same parent, whose
  -- first line is at or above `bottom`.
  local kk = k
  for i = k + 1, #starts do
    if starts[i].width < width or starts[i].lnum > bottom then
      break
    end
    if starts[i].width == width then
      kk = i
    end
  end
  local first = starts[k].lnum
  local _, last = block_range(lines, starts, kk)
  -- The block before it at the same level, its parent, and the first block after it at the
  -- same or a smaller indent.
  local prev, parent, after
  for i = k - 1, 1, -1 do
    if starts[i].width < width then
      parent = i
      break
    end
    if starts[i].width == width and not prev then
      prev = i
    end
  end
  for i = kk + 1, #starts do
    if starts[i].width <= width then
      after = i
      break
    end
  end
  local block = vim.list_slice(lines, first, last)

  -- Replace lines `from` to `to` with `new`, and move the cursor with the blocks to their new
  -- place, which starts at `block_start`.
  local function place(from, to, new, block_start)
    vim.api.nvim_buf_set_lines(0, from - 1, to, false, new)
    local shift = block_start - first
    vim.api.nvim_win_set_cursor(0, { row + shift, col })
    return shift, last + shift
  end

  if up then
    if prev then
      local pf, pl = block_range(lines, starts, prev)
      local new = vim.list_extend(vim.list_slice(block), vim.list_slice(lines, pl + 1, first - 1))
      return place(pf, last, vim.list_extend(new, vim.list_slice(lines, pf, pl)), pf)
    end
    -- A first child goes after the last line of its parent's previous sibling.
    if not parent then
      return 0, last
    end
    local uncle
    for i = parent - 1, 1, -1 do
      if starts[i].width < starts[parent].width then
        break
      end
      if starts[i].width == starts[parent].width then
        uncle = i
        break
      end
    end
    if not uncle then
      return 0, last
    end
    local _, ul = block_range(lines, starts, uncle)
    local new = vim.list_extend(vim.list_slice(block), vim.list_slice(lines, ul + 1, first - 1))
    return place(ul + 1, last, new, ul + 1)
  end

  if after and starts[after].width == width then
    local nf, nl = block_range(lines, starts, after)
    local new = vim.list_extend(vim.list_slice(lines, nf, nl), vim.list_slice(lines, last + 1, nf - 1))
    return place(first, nl, vim.list_extend(new, block), first + (nl - last))
  end
  -- A last child goes before the first child of its parent's next sibling.
  if not (parent and after and starts[after].width == starts[parent].width) then
    return 0, last
  end
  local head_end = starts[after + 1] and starts[after + 1].lnum - 1 or #lines
  while head_end > starts[after].lnum and lines[head_end] == "" do
    head_end = head_end - 1
  end
  local new = vim.list_extend(vim.list_slice(lines, last + 1, head_end), block)
  return place(first, head_end, new, first + (head_end - last))
end

-- The indent of a line that Enter, `o` or `O` opens. A new block between a block and its first
-- child becomes the first child, as Logseq 0.10.15's Enter does on a block with children; Logseq
-- adds a sibling only after a block with no children or a collapsed one. Every other line keeps
-- its indent: the function acts only on the bare bullet Neovim has just opened under the cursor,
-- and `=`, which runs in operator-pending mode, changes nothing.
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L428-L453
function M.indentexpr()
  local lnum = vim.v.lnum
  if vim.fn.mode(1):match("^no") or lnum < 2 or vim.fn.line(".") ~= lnum then
    return -1
  end
  if not vim.fn.getline(lnum):match("^%s*%-%s*$") then
    return -1
  end
  -- `o` on a closed fold opens the line after the fold, where Neovim copies the indent of the
  -- fold's last line. The new block goes at the folded block's level.
  local fold = vim.fn.foldclosed(lnum - 1)
  if fold > 0 then
    return vim.fn.indent(fold)
  end
  local lines = vim.api.nvim_buf_get_lines(0, 0, lnum + 1, false)
  local starts, in_code = outline(lines)
  if in_code[lnum] then
    return -1
  end
  local above, below
  for _, start in ipairs(starts) do
    if start.lnum < lnum then
      above = start
    elseif start.lnum == lnum + 1 then
      below = start
    end
  end
  if not (above and below and below.width > above.width) then
    return -1
  end
  return vim.fn.indent(below.lnum)
end

-- Returns the keys for `o` and Enter that open a new block below the whole block at line `lnum`:
-- after its property lines and any other lines above its first child, so those lines stay on the
-- block. Neovim alone opens the new line right below the cursor, and the lines under it would
-- become the new block's. Logseq 0.10.15 keeps a block's built-in properties, such as `id::`, on
-- the block when Enter starts a new one:
-- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L298-L320
-- The keys move the cursor to the block's last line, open a line, and write the bullet at the
-- level `M.indentexpr` gives. Returns nil, and the caller sends Neovim's own key, when the block
-- is one line long, when `lnum` is above the first block, in a code fence, in a closed fold or on
-- a blank line after the block, below a line at the left edge that ends the block, or when the
-- block's last line has no indent for `<C-u>` to clear.
local function keys_to_open_below_block(lnum)
  if vim.fn.foldclosed(lnum) > 0 then
    return nil
  end
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  local starts, in_code = outline(lines)
  if in_code[lnum] then
    return nil
  end
  local k
  for i, start in ipairs(starts) do
    if start.lnum > lnum then
      break
    end
    k = i
  end
  if not k then
    return nil
  end
  local first, after = starts[k], starts[k + 1]
  -- A block's lines are indented, or empty, as Logseq writes them. A line at the left edge that
  -- starts no block ends it, such as a journal's `#` title in the Journals view, which follows the
  -- last block of the journal before it. On a page edited by hand with such a line inside a block,
  -- `o` below that line falls back to Neovim's own `o`.
  local stop = after and after.lnum - 1 or #lines
  local last = first.lnum
  while last < stop and (lines[last + 1] == "" or lines[last + 1]:match("^%s") or in_code[last + 1]) do
    last = last + 1
  end
  while last > first.lnum and lines[last]:match("^%s*$") do
    last = last - 1
  end
  -- `<C-u>` clears the indent Neovim copies from the block's last line. With no indent to clear, it
  -- would join the new line to that line.
  if last == first.lnum or lnum > last or not (vim.bo.autoindent and lines[last]:match("^%s")) then
    return nil
  end
  -- A block with children gets a new first child, as in `M.indentexpr`.
  local level = after and after.width > first.width and after or first
  local indent = lines[level.lnum]:match("^%s*")
  return ("<Cmd>call cursor(%d, %d)<CR>"):format(last, #lines[last] + 1), "<C-u>" .. indent .. "- ", last
end

-- `.` after `o` repeats the count and the text typed after the bullet. Neovim's own `.` would
-- repeat the `o` and the text but not the move to the block's last line, so on another block with
-- properties it would open the new block above them. After `o`, lsg runs `g@l` with `operatorfunc`
-- set to `M.repeat_open`, as `:h :map-operator` describes, so `.` repeats `g@l` and opens the new
-- block as `o` does, with no repeat plugin. `repeat_state` holds the count and the text, and is nil
-- while lsg runs `g@l` only to set what `.` repeats.
local repeat_state

-- Open `count` blocks below the cursor's block, each holding `text`, as `o` and the `.` after it do.
-- The first goes after the block's last line; each other block goes after the one before it, at
-- its level, as Neovim's own `o` repeats with a count.
local function open_blocks(count, text)
  local _, bullet, last = keys_to_open_below_block(vim.fn.line("."))
  if last then
    vim.fn.cursor(last, 1)
    vim.cmd("normal! o" .. vim.keycode(bullet) .. text)
  else
    vim.cmd("normal! o" .. text)
  end
  for _ = 2, count do
    vim.cmd("normal! o" .. text)
  end
end

-- Make `.` repeat `count` new blocks holding `text`.
local function set_repeat(count, text)
  repeat_state = nil
  vim.go.operatorfunc = "v:lua.require'lsg.outline'.repeat_open"
  vim.cmd("normal! g@l")
  repeat_state = { count = count, text = text }
end

-- The `operatorfunc` that `.` calls after `o`. A count given to `.` replaces the count of `o`.
function M.repeat_open()
  local state = repeat_state
  if not state then
    return
  end
  local count = vim.v.count > 0 and vim.v.count or state.count
  open_blocks(count, state.text)
  set_repeat(count, state.text)
end

-- The `o` whose insert mode has just ended: its count, the typed text, and `copies`, the number of
-- blocks lsg writes. `M.finish_open` reads it and clears it.
local pending_open

-- Run by `o` after insert mode ends, before any key typed after it: for `o` with a count, add the
-- second and later blocks in the same undo step, then make `.` repeat the whole `o`.
function M.finish_open()
  local state = pending_open
  pending_open = nil
  if not state then
    return
  end
  for _ = 2, state.copies do
    vim.cmd("undojoin | normal! o" .. state.text)
  end
  set_repeat(state.count, state.text)
end

-- When the insert mode that `o` started ends, read the text typed after the bullet, run
-- `M.finish_open`, and remove this autocommand. `prefix` holds the keys that wrote the bullet.
-- `copies` is the number of blocks lsg writes in all, or 1 when Neovim's own `o` writes them.
local function finish_after_insert(buf, count, prefix, copies)
  pending_open = nil
  vim.api.nvim_create_autocmd("ModeChanged", {
    group = vim.api.nvim_create_augroup("lsg-open-block-" .. buf, { clear = true }),
    buffer = buf,
    callback = function()
      -- Skip the mode changes that happen while the person is still typing: lsg creates this
      -- autocommand before `o` enters insert mode, `<C-o>` runs one command and returns to insert
      -- mode, and completion menus change the mode within insert mode.
      local mode = vim.v.event.new_mode
      if mode:match("^i") or mode:match("^ni") then
        return
      end
      if mode == "n" then
        local text = vim.fn.getreg(".")
        if vim.startswith(text, prefix) then
          text = text:sub(#prefix + 1)
        end
        pending_open = { count = count, text = text, copies = copies }
        -- A key fed to the front of the input runs before the keys after `<Esc>`, even in a macro.
        vim.api.nvim_feedkeys(vim.keycode("<Cmd>lua require('lsg.outline').finish_open()<CR>"), "ni", false)
      end
      return true
    end,
  })
end

-- What `.` repeats after normal-mode `<Tab>` or `<S-Tab>`: the direction (`indent`) and the
-- `count`. lsg clears it before the `g@l` that records the key for `.`, so that `g@l` moves no
-- block, as `repeat_state` does for `o`.
local indent_outdent_repeat

-- Move the cursor's block with its children `count` levels in or out, in one undo step, and make
-- `.` repeat the move. Returns false when the cursor is in no block or in a code fence.
local function indent_outdent_in_normal_mode(indent, count)
  if not indent_outdent_block(indent) then
    return false
  end
  for _ = 2, count do
    pcall(vim.cmd.undojoin)
    indent_outdent_block(indent)
  end
  indent_outdent_repeat = nil
  vim.go.operatorfunc = "v:lua.require'lsg.outline'.repeat_indent_outdent"
  vim.cmd("normal! g@l")
  indent_outdent_repeat = { indent = indent, count = count }
  return true
end

-- The `operatorfunc` that `.` calls after normal-mode `<Tab>` or `<S-Tab>`. A count given to `.`
-- replaces the count of the key.
function M.repeat_indent_outdent()
  local state = indent_outdent_repeat
  if not state then
    return
  end
  indent_outdent_in_normal_mode(state.indent, vim.v.count > 0 and vim.v.count or state.count)
end

-- What `.` repeats after `p` or `P` on a lone `-` or with a video or tweet URL: the key, the
-- register and the count. lsg clears it before the `g@l` that records the put for `.`, as
-- `repeat_state` does for `o`.
local put_repeat

-- Put `count` copies of register `reg` with `key`, `p` or `P`, for the two puts that Logseq's paste
-- changes. On a lone `-` the text goes after a space, as typing does, so `-` with `[[Page]]`
-- becomes `- [[Page]]`. A video or tweet URL goes in as the embed that Logseq's paste writes, such
-- as `{{video https://youtu.be/…}}` (see `lsg.paste_macro`), and the register keeps the bare URL. `.`
-- repeats the put.
function M.logseq_put(reg, count, key)
  local typed = key
  local line = vim.api.nvim_get_current_line()
  if line:match("^%s*%-$") then
    vim.api.nvim_set_current_line(line .. " ")
    vim.fn.cursor(vim.fn.line("."), #line + 1)
    key = "p"
  end
  local embed = require("lsg.paste_macro").macro(vim.fn.getreg(reg))
  if embed then
    local lnum, col = unpack(vim.api.nvim_win_get_cursor(0))
    local text = vim.api.nvim_get_current_line()
    -- `p` puts after the character under the cursor, and `P` before it.
    local at = col
    if key == "p" and #text > 0 then
      at = vim.str_utf_end(text, col + 1) + col + 1
    end
    local put = embed:rep(math.max(count, 1))
    vim.api.nvim_buf_set_text(0, lnum - 1, at, lnum - 1, at, { put })
    -- The cursor ends on the last character put, and `'[` and `']` mark the text put, as after
    -- Vim's own `p`. This put skips a global `p` mapping, such as yanky.nvim's, so yanky's
    -- highlight and its cycling through earlier yanks don't follow it.
    vim.api.nvim_win_set_cursor(0, { lnum, at + #put - 1 })
    vim.api.nvim_buf_set_mark(0, "[", lnum, at, {})
    vim.api.nvim_buf_set_mark(0, "]", lnum, at + #put - 1, {})
  else
    vim.cmd(("normal! \"%s%s%s"):format(reg, count > 0 and count or "", key))
  end
  -- `g@l` moves the `'[` and `']` marks onto one character, so lsg sets them back on the text
  -- put, as Vim's `p` leaves them for `` `[v`] ``.
  local first, last = vim.api.nvim_buf_get_mark(0, "["), vim.api.nvim_buf_get_mark(0, "]")
  put_repeat = nil
  vim.go.operatorfunc = "v:lua.require'lsg.outline'.repeat_put"
  vim.cmd("normal! g@l")
  vim.api.nvim_buf_set_mark(0, "[", first[1], first[2], {})
  vim.api.nvim_buf_set_mark(0, "]", last[1], last[2], {})
  put_repeat = { reg = reg, count = count, key = typed }
end

-- The `operatorfunc` that `.` calls after a put by `M.logseq_put`. A count given to `.` replaces
-- the count of the put.
function M.repeat_put()
  local state = put_repeat
  if not state then
    return
  end
  M.logseq_put(state.reg, vim.v.count > 0 and vim.v.count or state.count, state.key)
end

-- Returns the keys that run `key`'s global mapping, such as the one LazyVim's yanky.nvim extra
-- adds, or `key` itself when there is none, so the buffer's `p` and `P` change nothing off a lone
-- `-`.
local function global_put(key)
  for _, map in ipairs(vim.api.nvim_get_keymap("n")) do
    if map.lhs == key then
      if map.callback and map.expr == 1 then
        return map.callback() or ""
      elseif map.callback then
        M.global_put_callback = map.callback
        return "<Cmd>lua require('lsg.outline').global_put_callback()<CR>"
      elseif map.rhs and map.rhs ~= "" then
        return map.rhs
      end
    end
  end
  return key
end

-- The keys Enter types to start a new block: at the end of a block's first line, after the lines
-- that stay on the block, such as its properties; anywhere else, Neovim's own Enter, which
-- splits the block or continues the line as `comments` says. With `any_line`, as Shift+Enter in
-- document mode, the end of any line of the block starts the new block after the block's lines.
local function new_block_keys(lnum, any_line)
  local start = any_line or outline({ vim.fn.getline(lnum) })[1]
  if vim.fn.pumvisible() == 0 and start and vim.fn.col(".") == #vim.fn.getline(lnum) + 1 then
    local move, bullet = keys_to_open_below_block(lnum)
    if move then
      return move .. "<CR>" .. bullet
    end
  end
  return "<CR>"
end

-- Add a line to the block under the cursor in insert mode, aligned with the block's text, and move
-- the text after the cursor onto it. Returns false, and changes nothing, in a code fence or above
-- the first block.
local function continue_block()
  local lnum, col = vim.fn.line("."), vim.fn.col(".") - 1
  local lines = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  local starts, in_code = outline(lines)
  local block
  for _, start in ipairs(starts) do
    if start.lnum > lnum then
      break
    end
    block = start
  end
  if in_code[lnum] or not block then
    return false
  end
  local indent = lines[block.lnum]:match("^%s*") .. "  "
  local line = lines[lnum]
  vim.api.nvim_buf_set_lines(0, lnum - 1, lnum, false, { line:sub(1, col), indent .. line:sub(col + 1) })
  vim.api.nvim_win_set_cursor(0, { lnum + 1, #indent })
  return true
end

-- Enter in document mode: add a line to the block, or, in a code fence or above the first block,
-- type Enter as outside document mode.
function M.continue_block()
  if not continue_block() then
    vim.api.nvim_feedkeys(vim.keycode(new_block_keys(vim.fn.line("."))), "ni", false)
  end
end

M.indent_outdent_block = indent_outdent_block
M.outline = outline
M.block_range = block_range
M.move_block = move_block

-- Give a new, empty buffer of a page with no file one empty bullet, as Logseq shows an empty page.
-- The buffer stays unmodified, so the file appears only once the person types and saves.
---@param buf integer
function M.seed_bullet(buf)
  if not vim.api.nvim_buf_is_valid(buf) or vim.bo[buf].modified then
    return
  end
  if vim.api.nvim_buf_line_count(buf) ~= 1 or vim.api.nvim_buf_get_lines(buf, 0, 1, false)[1] ~= "" then
    return
  end
  local name = vim.api.nvim_buf_get_name(buf)
  if name == "" or vim.uv.fs_stat(name) then
    return
  end
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, { "-" })
  -- Logseq writes a page's file only once you type, so `:wall` skips a page you only opened.
  vim.bo[buf].modified = false
end

-- Runs `edit(...)` in insert mode and returns what it returns. When the edit moves the text before
-- the cursor, as a change of indent or a block move does, a completion answer asked for before the
-- edit would replace the wrong columns or the wrong line: blink.cmp moves only the end of the
-- answer's range, by as many columns as the cursor moved. So the completion asks again.
local function keep_completion(edit, ...)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local before = vim.api.nvim_get_current_line():sub(1, col)
  local result = { edit(...) }
  local blink = package.loaded["blink.cmp"]
  if blink and blink.is_active() then
    local row_after, col_after = unpack(vim.api.nvim_win_get_cursor(0))
    if row_after ~= row or vim.api.nvim_get_current_line():sub(1, col_after) ~= before then
      require("blink.cmp.completion.trigger").hide()
      blink.show()
    end
  end
  return unpack(result)
end

-- Insert-mode Tab and Shift+Tab: the next snippet field while a snippet is active, otherwise the
-- block's indent, as normal-mode Tab changes it, otherwise the key's own meaning.
---@param indent boolean
function M.indent_in_insert_mode(indent)
  local direction = indent and 1 or -1
  if vim.snippet.active({ direction = direction }) then
    vim.snippet.jump(direction)
  elseif not keep_completion(indent_outdent_block, indent) then
    vim.api.nvim_feedkeys(vim.keycode(indent and "<Tab>" or "<S-Tab>"), "ni", false)
  end
end

-- Set the editing options and keys in a Logseq graph buffer.
---@param buf integer
function M.attach(buf)
  -- FileType runs again when Neovim reads the file again, as `:edit!` or `:checktime` does after
  -- another program saves the page. The options and autocommands below are set again, because the
  -- Markdown ftplugin resets the options, but the keys are set only once per buffer. blink.cmp sets its
  -- insert-mode keys once per buffer on InsertEnter, wrapping the keys it finds, and sets none in a
  -- buffer that already holds one of its keys; setting lsg's `<CR>` and `<Tab>` again would replace
  -- blink.cmp's, and Enter and Tab would stop picking from the completion menu.
  local mapped = false
  for _, m in ipairs(vim.api.nvim_buf_get_keymap(buf, "n")) do
    mapped = mapped or (m.lhs == "o" and m.desc == require("lsg.keymap").desc("Open block below"))
  end
  local function map(mode, lhs, rhs, opts)
    if not mapped then
      require("lsg.keymap").set(mode, lhs, rhs, opts)
    end
  end
  -- A page with no file opens holding one empty bullet. A journal gets its bullet from `:Lsg journal`,
  -- because the server may write a template into it.
  local root = garden_root(buf)
  local name = vim.api.nvim_buf_get_name(buf)
  local pages = root and require("lsg.title").note_folders(root).pages
  if root and vim.startswith(name, root .. "/" .. pages .. "/") then
    vim.schedule(function()
      M.seed_bullet(buf)
    end)
  end
  -- The first character typed after a line's lone `-` starts the block's text after a space. A second
  -- `-` stays, so `--` and `---` type as written. Inside a code fence the `-` is code, such as a YAML
  -- list item or a diff line, so the character follows it as typed.
  vim.api.nvim_create_autocmd("InsertCharPre", {
    group = vim.api.nvim_create_augroup("lsg-empty-bullet-" .. buf, { clear = true }),
    buffer = buf,
    callback = function()
      local line = vim.api.nvim_get_current_line()
      if vim.v.char ~= " " and vim.v.char ~= "-" and line:match("^%s*%-$") and vim.fn.col(".") == #line + 1 then
        local lnum = vim.fn.line(".")
        local _, in_code = outline(vim.api.nvim_buf_get_lines(buf, 0, lnum, false))
        if not in_code[lnum] then
          vim.v.char = " " .. vim.v.char
        end
      end
    end,
  })
  -- `p` and `P` on a lone `-` put the text after a space, as typing does. Escape after `o` leaves
  -- `-` without the space that `o` wrote, and Neovim's own `p` would put `-[[Page]]`, which Logseq
  -- doesn't read as a block. Logseq pastes into an empty block's text. `p` and `P` of a video or
  -- tweet URL put the embed that Logseq's paste writes. Otherwise, and for a register that holds
  -- whole lines, the keys do what they do without lsg, yanky.nvim's put included.
  for _, key in ipairs({ "p", "P" }) do
    map("n", key, function()
      local reg = vim.v.register
      if
        vim.fn.getregtype(reg) == "v"
        and (
          vim.api.nvim_get_current_line():match("^%s*%-$") or require("lsg.paste_macro").macro(vim.fn.getreg(reg))
        )
      then
        return ("<Cmd>lua require('lsg.outline').logseq_put(%q, %d, %q)<CR>"):format(reg, vim.v.count, key)
      end
      return global_put(key)
    end, { buffer = buf, expr = true, remap = true, desc = key == "p" and "Put after" or "Put before" })
  end
  -- A property typed on the page's first block makes it the page's properties, so `key:: ` at the
  -- start of that block's line drops the line's `- `. Logseq 0.10.15 writes the first block of a
  -- page without its `-` when the block's first line holds `:: `, and reads the lines before the
  -- first `-` as the page's properties:
  -- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/file/core.cljs#L34-L46
  -- lsg acts only when the line starts with a key, so `:: ` typed later in a block's text stays.
  -- The dash goes as the person types the space after `::`. Neovim skips `TextChangedI` while keys
  -- are still waiting, as in a macro or `.`, so leaving insert mode checks the lines it changed.
  local group = vim.api.nvim_create_augroup("lsg-page-property-" .. buf, { clear = true })
  local function drop_dash(top, bottom)
    local lines = vim.api.nvim_buf_get_lines(buf, 0, bottom, false)
    local first
    for i, line in ipairs(lines) do
      if line:match("%S") then
        first = i
        break
      end
    end
    if not first or first < top or not lines[first]:match("^%- [^%s:]+:: ") then
      return
    end
    local cursor = vim.api.nvim_win_get_cursor(0)
    vim.api.nvim_buf_set_lines(buf, first - 1, first, false, { lines[first]:sub(3) })
    if cursor[1] == first then
      vim.api.nvim_win_set_cursor(0, { first, math.max(cursor[2] - 2, 0) })
    end
  end
  vim.api.nvim_create_autocmd("TextChangedI", {
    group = group,
    buffer = buf,
    callback = function()
      local lnum = vim.fn.line(".")
      drop_dash(lnum, lnum)
    end,
  })
  vim.api.nvim_create_autocmd("InsertLeave", {
    group = group,
    buffer = buf,
    callback = function()
      local top, bottom = vim.fn.line("'["), vim.fn.line("']")
      if top > 0 and bottom >= top then
        drop_dash(top, bottom)
      end
    end,
  })
  -- In Logseq, Enter at the end of a block starts a new block: the block's first child when the
  -- block has children (see `M.indentexpr`), and its next sibling otherwise. Enter inside a block
  -- splits it. Neovim's Markdown ftplugin keeps `- ` to a list item's first line
  -- (`fb:-`) and leaves `r` and `o` out of `formatoptions`. With `b:-`, `r` and `o`, the new line
  -- starts with `- ` at the block's indent. Vim's `<C-d>` then outdents the new block, as
  -- Logseq's Enter does on an empty last child, and `<C-u>` deletes the `- ` to continue the
  -- block, as Logseq's Shift+Enter does.
  -- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2449-L2519
  vim.bo[buf].comments = "b:-,n:>"
  -- Logseq indents blocks with tabs. LazyVim and Neovim's Markdown ftplugin set `expandtab`, which
  -- would indent a moved block with spaces that Logseq reads as part of the text.
  vim.bo[buf].expandtab = false
  vim.bo[buf].shiftwidth = 0
  vim.bo[buf].formatoptions = vim.bo[buf].formatoptions:gsub("[ro]", "") .. "ro"
  vim.bo[buf].formatexpr = "v:lua.require'lsg.outline'.formatexpr()"
  -- A new block between a block and its first child goes at the child's indent. `indentkeys`
  -- keeps the indent from changing as the person types.
  vim.bo[buf].indentexpr = "v:lua.require'lsg.outline'.indentexpr()"
  vim.bo[buf].indentkeys = "o,O"
  -- `o` on a block with properties or other lines below its first line, and Enter at the end of
  -- that first line, open the new block after those lines, which stay on the block. Enter inside
  -- the line still splits the block, and Enter at the end of a later line continues the block.
  -- `.` repeats `o`, as the comment above `repeat_state` describes. For `o` with a count, lsg writes
  -- the second and later blocks itself, because Neovim's own count would repeat the keys that write
  -- the first block's bullet.
  map("n", "o", function()
    local count = vim.v.count1
    local move, bullet = keys_to_open_below_block(vim.fn.line("."))
    if not move then
      finish_after_insert(buf, count, "", 1)
      return count .. "o"
    end
    finish_after_insert(buf, count, vim.keycode(bullet), count)
    return move .. "o" .. bullet
  end, { buffer = buf, expr = true, desc = "Open block below" })
  -- In document mode, Enter adds a line to the block and Shift+Enter starts a new block, as in
  -- Logseq, unless `:shortcut/doc-mode-enter-for-new-block? true` is set in `logseq/config.edn`.
  -- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2520-L2532
  map("i", "<CR>", function()
    if vim.fn.pumvisible() == 0 and enter_adds_line(buf) then
      return "<Cmd>lua require('lsg.outline').continue_block()<CR>"
    end
    return new_block_keys(vim.fn.line("."))
  end, { buffer = buf, expr = true, desc = "New block" })

  -- Shift+Enter adds a line to the block under the cursor, as Logseq does, aligned with the
  -- block's text, which sits two spaces right of its bullet. Neovim reads Shift+Enter apart from
  -- Enter when the terminal reports it; Alt+Enter is the key for a terminal that does not. With the
  -- completion menu open, in a code fence or above the first block, the key acts as Enter.
  for _, key in ipairs({ "<S-CR>", "<M-CR>" }) do
    map("i", key, function()
      if vim.fn.pumvisible() == 0 and enter_adds_line(buf) then
        vim.api.nvim_feedkeys(vim.keycode(new_block_keys(vim.fn.line("."), true)), "ni", false)
      elseif vim.fn.pumvisible() == 1 or not continue_block() then
        vim.api.nvim_feedkeys(vim.keycode("<CR>"), "mi", false)
      end
    end, { buffer = buf, desc = "Continue block" })
  end

  -- Tab and Shift+Tab move the block and its children one level in or out, as Logseq does while
  -- editing a block and on a selected block, which is where Escape leaves a Logseq user; in
  -- visual mode they move the selected blocks, the selection follows them, and a count repeats
  -- the move. In normal mode `.` repeats the move. While a snippet is active, insert-mode Tab
  -- jumps to the snippet's next field; while sidekick.nvim shows an edit suggestion, normal-mode
  -- Tab jumps to or applies it. On a line in a code fence or above the first block, the key keeps
  -- its LazyVim meaning. blink.cmp calls this key when it has nothing to do with Tab.
  -- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2816-L2847
  --
  -- Neovim reads `<C-i>` as `<Tab>` unless the terminal tells them apart and both keys are mapped
  -- (`:h CTRL-I`), so lsg maps `<C-i>` to Neovim's own jump forward.
  map("n", "<C-i>", "<C-i>", { buffer = buf, desc = "Jump forward" })
  for key, indent in pairs({ ["<Tab>"] = true, ["<S-Tab>"] = false }) do
    map("n", key, function()
      local count = vim.v.count1
      local nes = package.loaded["sidekick.nes"]
      if indent and nes and nes.have() and (nes.jump() or nes.apply()) then
        return
      end
      if not indent_outdent_in_normal_mode(indent, count) and indent then
        vim.cmd("normal! " .. count .. "\t")
      end
    end, { buffer = buf, desc = indent and "Indent block" or "Outdent block" })
    -- An `expr` key that returns a `<Cmd>` key, so that blink.cmp, which wraps Tab, runs it before
    -- the keys typed after it. blink.cmp schedules a wrapped key that is not an `expr`, and the
    -- schedule waits for the keys already typed: `/query` typed right after Tab would land first.
    map("i", key, function()
      return ("<Cmd>lua require('lsg.outline').indent_in_insert_mode(%s)<CR>"):format(indent)
    end, { buffer = buf, expr = true, desc = indent and "Indent block" or "Outdent block" })
    map("x", key, function()
      local count = vim.v.count1
      local top, bottom = vim.fn.line("v"), vim.fn.line(".")
      if top > bottom then
        top, bottom = bottom, top
      end
      vim.cmd("normal! \27")
      local moved = 0
      for _ = 1, count do
        local ok, shift = indent_outdent_block(indent, top + moved, bottom + moved)
        if not ok then
          vim.api.nvim_feedkeys(vim.keycode("gv" .. key), "n", false)
          return
        end
        moved = moved + shift
      end
      vim.api.nvim_buf_set_mark(0, "<", top + moved, 0, {})
      vim.api.nvim_buf_set_mark(0, ">", bottom + moved, math.max(#vim.fn.getline(bottom + moved) - 1, 0), {})
      vim.cmd("normal! gv")
    end, { buffer = buf, desc = indent and "Indent blocks" or "Outdent blocks" })
  end

  -- Alt+k and Alt+j move the block with its children past the block before or after it, as
  -- Logseq's `mod+shift+up` and `mod+shift+down` do, where LazyVim moves one line. In visual
  -- mode they move the selected blocks, and the selection follows them. A line in a code fence
  -- or above the first block keeps LazyVim's line move.
  -- https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L285-L289
  for key, up in pairs({ ["<A-k>"] = true, ["<A-j>"] = false }) do
    local desc = up and "Move block up" or "Move block down"
    map("n", key, function()
      local count = vim.v.count1
      if not move_block(up) then
        pcall(vim.cmd, up and ("move .-" .. (count + 1)) or ("move .+" .. count))
        vim.cmd("normal! ==")
        return
      end
      for _ = 2, count do
        move_block(up)
      end
    end, { buffer = buf, desc = desc })
    map("i", key, function()
      if not keep_completion(move_block, up) then
        local line_move = up and "<esc><cmd>m .-2<cr>==gi" or "<esc><cmd>m .+1<cr>==gi"
        vim.api.nvim_feedkeys(vim.keycode(line_move), "ni", false)
      end
    end, { buffer = buf, desc = desc })
    map("x", key, function()
      local count = vim.v.count1
      local top, bottom = vim.fn.line("v"), vim.fn.line(".")
      if top > bottom then
        top, bottom = bottom, top
      end
      vim.cmd("normal! \27")
      local shift, last = move_block(up, top, bottom)
      if not shift then
        local line_move = up and ("'<,'>move '<-" .. (count + 1)) or ("'<,'>move '>+" .. count)
        vim.api.nvim_feedkeys(vim.keycode("gv:<C-u>" .. line_move .. "<cr>gv=gv"), "n", false)
        return
      end
      -- The selection keeps its lines, ending at the last line of the moved blocks.
      bottom = math.min(bottom, last - shift)
      local moved = shift
      for _ = 2, count do
        moved = moved + move_block(up, top + moved, bottom + moved)
      end
      vim.api.nvim_buf_set_mark(0, "<", top + moved, 0, {})
      vim.api.nvim_buf_set_mark(0, ">", bottom + moved, math.max(#vim.fn.getline(bottom + moved) - 1, 0), {})
      vim.cmd("normal! gv")
    end, { buffer = buf, desc = up and "Move blocks up" or "Move blocks down" })
  end
end

return M
