-- Write a fold changed in Neovim back to the page, as Logseq does: a block with children whose fold
-- is closed gets `collapsed:: true`, and one whose fold is open loses it. Neovim has no event for a
-- fold change, so the fold keys are wrapped in the buffer, and a click in the fold column is
-- noticed when the mouse button comes up.
--
-- Only the folds a person changes are written. Vim also opens folds by itself, such as when a `/`
-- search, `u`, a mark or a quickfix jump lands in a folded block, as `'foldopen'` lists. Logseq
-- 0.10.15 leaves the file alone when its search lands in a collapsed block: it zooms into the
-- block instead (`handle-action :open-block` in src/main/frontend/components/cmdk.cljs), and only
-- a click on the arrow, a shortcut or a menu item writes `collapsed::`. So a fold Vim opened keeps
-- `collapsed:: true` in the page, even after a fold key runs on another block.
local M = {}

-- The keys that open or close folds, each run as Neovim's own command with its count. After the
-- word every lsg keymap starts with, each description says what the key does, so a person can
-- tell the keys apart in which-key's `z` popup and the keymaps picker, even when the popup or the
-- picker cuts the description short.
M.keys = {
  { "zc", "Close fold (writes collapsed::)" },
  { "zo", "Open fold (writes collapsed::)" },
  { "za", "Toggle fold (writes collapsed::)" },
  { "zC", "Close folds recursively (writes collapsed::)" },
  { "zO", "Open folds recursively (writes collapsed::)" },
  { "zA", "Toggle folds recursively (writes collapsed::)" },
  { "zM", "Close all folds (writes collapsed::)" },
  { "zR", "Open all folds (writes collapsed::)" },
}

local function is_property(line)
  return line:match("^%s*[^%s:]+::%s") ~= nil or line:match("^%s*[^%s:]+::$") ~= nil
end

-- The blocks of `lines` that have children: the first line of each, its indent, and the last line
-- of its first line and properties. A `- ` line inside a code fence starts no block.
local function parents(lines)
  local starts, fenced = {}, false
  for i, line in ipairs(lines) do
    local indent = line:match("^(%s*)%- ") or line:match("^(%s*)%-$")
    if indent and not fenced then
      starts[#starts + 1] = { lnum = i, indent = indent }
    end
    local body = line:gsub("^%s*", ""):gsub("^%- ", "")
    if body:match("^```") or body:match("^~~~") then
      fenced = not fenced
    end
  end
  local found = {}
  for k, block in ipairs(starts) do
    local child = starts[k + 1]
    if child and #child.indent > #block.indent then
      local last = block.lnum
      while last + 1 < child.lnum and is_property(lines[last + 1]) do
        last = last + 1
      end
      block.properties_end = last
      -- The last line of the block and its children: the line before the next block at its indent
      -- or less, or the last line of the page.
      block.last = #lines
      for j = k + 1, #starts do
        if #starts[j].indent <= #block.indent then
          block.last = starts[j].lnum - 1
          break
        end
      end
      found[#found + 1] = block
    end
  end
  return found
end

-- The fold state of each block with children in the current window, by its first line: the value
-- of `foldclosed()`, which is the line itself for a closed fold, -1 for an open one, and an earlier
-- line for a block inside a parent's closed fold.
function M.snapshot(buf)
  local states = {}
  for _, block in ipairs(parents(vim.api.nvim_buf_get_lines(buf, 0, -1, false))) do
    states[block.lnum] = vim.fn.foldclosed(block.lnum)
  end
  return states
end

-- The blocks whose fold the person opened or closed since `before`: each one that shows on the
-- screen before and after, with its fold open one time and closed the other. A block that comes
-- out of a parent's closed fold, or goes into one, keeps its own state, so it is left out.
function M.changed(buf, before)
  local found = {}
  for lnum, was in pairs(before) do
    local now = vim.fn.foldclosed(lnum)
    local shown = function(value)
      return value == -1 or value == lnum
    end
    if shown(was) and shown(now) and was ~= now then
      found[lnum] = true
    end
  end
  return found
end

-- The blocks with children whose lines include `lnum`, from the outermost to the innermost.
local function around(buf, lnum)
  local found = {}
  for _, block in ipairs(parents(vim.api.nvim_buf_get_lines(buf, 0, -1, false))) do
    if block.lnum <= lnum and lnum <= block.last then
      found[#found + 1] = block.lnum
    end
  end
  return found
end

-- Make each block with children agree with its fold in the current window, or only the blocks
-- whose first lines are keys of `only`. A block inside a closed fold of its parent shows no fold of
-- its own, and a block has no fold before the server's first folding answer, so either keeps its
-- line. The edits run from the bottom, so the line numbers above them stay right.
function M.reconcile(buf, only)
  if not vim.bo[buf].modifiable then
    return
  end
  local lines = vim.api.nvim_buf_get_lines(buf, 0, -1, false)
  local blocks = parents(lines)
  local zoom, win = require("lsg.zoom"), vim.api.nvim_get_current_win()
  for k = #blocks, 1, -1 do
    local block = blocks[k]
    local closed = vim.fn.foldclosed(block.lnum)
    -- In a zoomed window, the folds around the zoomed block and its own fold are the zoom's.
    local mine = not zoom.owns(win, block.lnum) and (only == nil or only[block.lnum])
    if mine and vim.fn.foldlevel(block.lnum) > 0 and (closed == block.lnum or closed == -1) then
      local line
      for i = block.lnum + 1, block.properties_end do
        if lines[i]:match("^%s*collapsed::") then
          line = i
          break
        end
      end
      if closed == block.lnum then
        local want = block.indent .. "  collapsed:: true"
        if not line then
          vim.api.nvim_buf_set_lines(buf, block.properties_end, block.properties_end, false, { want })
        elseif not lines[line]:match("^%s*collapsed::%s*true%s*$") then
          vim.api.nvim_buf_set_lines(buf, line - 1, line, false, { want })
        end
      elseif line then
        vim.api.nvim_buf_set_lines(buf, line - 1, line, false, {})
      end
    end
  end
end

-- The buffer version of the server's last folding answer, by buffer, and of each request it has
-- not answered yet, by request id.
local answered, asked = {}, {}

-- Wait up to a second until the folds come from the buffer as it is now. After an edit, such as
-- `u` or the line `reconcile` writes, the folds come from the old text until the server answers;
-- a fold the answer adds inside a closed fold starts closed, so a key run before then could
-- write `collapsed:: true` on a block that was open.
local function wait_for_folds(buf)
  vim.wait(1000, function()
    return answered[buf] == vim.lsp.util.buf_versions[buf]
  end, 10)
end

-- Each window where the plugin still has to close the collapsed blocks, mapped to the buffer the
-- window showed when the plugin added it to the list.
local to_close = {}

-- Whether Neovim holds folds from the server's ranges for `buf`. `vim.lsp.foldclose()`
-- does nothing until then: Neovim makes that fold state on the first evaluation of
-- `vim.lsp.foldexpr()`, a moment after the server's first folding answer, and drops it whenever
-- `foldexpr` changes, as LazyVim's FileType autocommand changes it when a file is read again.
local function has_folds(win, buf)
  return vim.api.nvim_win_call(win, function()
    for lnum = 1, vim.api.nvim_buf_line_count(buf) do
      if vim.lsp.foldexpr(lnum) ~= "0" then
        return true
      end
    end
    return false
  end)
end

-- Whether the window takes its folds from the server's ranges. LazyVim sets Tree-sitter's
-- `foldexpr` on `FileType`, and until the plugin's own setting follows, `foldclose` has no fold
-- to close.
local function folds_with_server(win)
  return vim.wo[win].foldmethod == "expr" and vim.wo[win].foldexpr:find("vim.lsp.foldexpr", 1, true) ~= nil
end

-- Once the last folding answer is for the buffer as it is now, close the server's `region`
-- folds in each window on the list. The server marks the fold of each block that has a
-- `collapsed:: true` line with the kind `region`.
local waiting_for_normal = {}
local function close_collapsed(buf)
  if answered[buf] ~= vim.lsp.util.buf_versions[buf] then
    return
  end
  -- Closing a fold while the person types would move the text under the cursor. A picker's input
  -- is Insert mode too, and the answer may come while a picker opened just after the page is
  -- open, with no later answer to close the folds, so try again when Insert mode ends.
  if vim.api.nvim_get_mode().mode:match("^i") then
    if not waiting_for_normal[buf] then
      waiting_for_normal[buf] = true
      vim.api.nvim_create_autocmd("InsertLeave", {
        group = require("lsg").group,
        once = true,
        callback = function()
          waiting_for_normal[buf] = nil
          vim.schedule(function()
            if vim.api.nvim_buf_is_valid(buf) then
              -- An answer that comes in Insert mode makes Neovim wait to build the page's folds
              -- until Insert mode ends in the page's own buffer. When Insert mode was in a
              -- picker, that never happens, and the page would show no folds to close. Build
              -- them now in each window on the current tab page that folds by expression, as
              -- Neovim's handler would have, without opening any. `vim._foldupdate` is the call
              -- that handler makes; `pcall` keeps a change to it from stopping Neovim.
              for _, win in ipairs(vim.fn.win_findbuf(buf)) do
                if vim.api.nvim_win_get_tabpage(win) == vim.api.nvim_get_current_tabpage()
                  and vim.wo[win].foldmethod == "expr"
                then
                  pcall(vim._foldupdate, win, 0, vim.api.nvim_buf_line_count(buf))
                end
              end
              close_collapsed(buf)
            end
          end)
        end,
      })
    end
    return
  end
  for win, shown in pairs(to_close) do
    if not vim.api.nvim_win_is_valid(win) or vim.api.nvim_win_get_buf(win) ~= shown then
      to_close[win] = nil
    elseif shown == buf and folds_with_server(win) and has_folds(win, buf) then
      -- `foldclose` raises E490 on a line that has no fold yet, so keep the window on the list
      -- when it fails and try again on the next answer. An error in a scheduled callback would
      -- stop Neovim at the hit-enter prompt.
      if pcall(vim.lsp.foldclose, "region", win) then
        to_close[win] = nil
      end
    end
  end
end

-- Add `wins` to the windows where the plugin closes the collapsed blocks of `buf`, and close them
-- now if Neovim already has the server's folds. Neovim opens every fold when it reads the file
-- again, and a window that shows the buffer for the first time starts with every fold open.
local function queue_close_collapsed(buf, wins)
  for _, win in ipairs(wins) do
    to_close[win] = buf
  end
  close_collapsed(buf)
end

-- The buffers whose fold-column clicks write `collapsed::`.
local clicked_buffers = {}
local press, release = vim.keycode("<LeftMouse>"), vim.keycode("<LeftRelease>")
-- The fold state of each window that shows one of those buffers, from when the button went down.
local pressed = {}

local function on_press()
  pressed = {}
  for _, win in ipairs(vim.api.nvim_list_wins()) do
    local buf = vim.api.nvim_win_get_buf(win)
    if clicked_buffers[buf] then
      pressed[win] = vim.api.nvim_win_call(win, function()
        return M.snapshot(buf)
      end)
    end
  end
end

-- After a click in the column left of the text, make the clicked window's blocks agree with their
-- folds. Neovim's own fold column and LazyVim's status column each change the fold when the button
-- goes down, so by the time it comes up the fold has its new state. `vim.on_key` sees the release
-- before any mapping does, so the `<LeftRelease>` mapping that opens a clicked link still runs.
local function on_release()
  local mouse = vim.fn.getmousepos()
  local win = mouse.winid
  if win == 0 or not vim.api.nvim_win_is_valid(win) then
    return
  end
  local buf = vim.api.nvim_win_get_buf(win)
  if not clicked_buffers[buf] or not vim.api.nvim_buf_is_valid(buf) then
    return
  end
  local info = vim.fn.getwininfo(win)[1]
  if not info or mouse.wincol < 1 or mouse.wincol > info.textoff then
    return
  end
  local before = pressed[win]
  pressed = {}
  vim.api.nvim_win_call(win, function()
    -- Without the state from the press, such as when a mapping ate it, every block is made to agree.
    M.reconcile(buf, before and M.changed(buf, before))
  end)
  -- A click opens a fold around a zoomed block as it opens any other; close it again, as after a key.
  require("lsg.zoom").close_outside(win)
end

local watching = false
local function watch_clicks()
  if watching then
    return
  end
  watching = true
  -- Compare the key as typed: the `<LeftRelease>` mapping turns `key` into the mapping's command.
  vim.on_key(function(key, typed)
    if typed == press or key == press then
      -- The fold column changes the fold while the press is handled, after this function returns.
      on_press()
    elseif typed == release or key == release then
      -- Run after Neovim has handled the click, outside the key handler, where edits are allowed.
      vim.schedule(on_release)
    end
  end, vim.api.nvim_create_namespace("lsg.fold.click"))
end

-- The blocks a fold key writes: every block for `zM` and `zR`, which act on the whole page.
-- Otherwise, each block whose fold the key changed, and the folds the key acts on at the cursor:
-- the innermost for `zc`, `zo` and `za`, and every one around the cursor for `zC`, `zO` and `zA`.
-- So `zo` on a block that a search opened removes its `collapsed:: true`.
function M.targets(buf, key, before, cursor)
  if key == "zM" or key == "zR" then
    return nil
  end
  local only = M.changed(buf, before)
  local folds = around(buf, cursor)
  if key:match("^z[COA]$") then
    for _, lnum in ipairs(folds) do
      only[lnum] = true
    end
  elseif #folds > 0 then
    only[folds[#folds]] = true
  end
  return only
end

-- The `foldtext` of a Logseq graph window, which draws a closed fold at the screen columns its first
-- line has when open. Neovim draws each tab in fold text as one space (`:help fold-foldtext`), so a
-- block indented with tabs would start further left than its open line, while the marks other
-- plugins draw at the open line's columns, such as LazyVim's indent guides and render-markdown's
-- bullet, would cover its first characters.
M.text_option = "v:lua.require'lsg.fold'.text()"

-- `text` with each tab turned into the spaces it fills when the text starts at screen column `col`,
-- and the column after it.
local function expand_tabs(text, col)
  local out = {}
  for piece, tab in text:gmatch("([^\t]*)(\t?)") do
    if piece ~= "" then
      out[#out + 1] = piece
      col = col + vim.fn.strdisplaywidth(piece, col)
    end
    if tab ~= "" then
      local width = vim.fn.strdisplaywidth("\t", col)
      out[#out + 1] = (" "):rep(width)
      col = col + width
    end
  end
  return table.concat(out), col
end

-- The fold's text from the server, which leaves out the block's indent and bullet, after that
-- indent and bullet; or the fold's first line when the server gave no text.
function M.text()
  local line = vim.fn.getline(vim.v.foldstart)
  local text = vim.lsp.foldtext()
  if type(text) == "string" then
    if text == line then
      return (expand_tabs(line, 0))
    end
    text = { { text } }
  end
  local lead, col = expand_tabs(line:match("^%s*%- ") or line:match("^%s*"), 0)
  local chunks = { { lead } }
  for _, chunk in ipairs(text) do
    local piece
    piece, col = expand_tabs(chunk[1], col)
    chunks[#chunks + 1] = { piece, chunk[2] }
  end
  return chunks
end

---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  answered[buf] = nil
  clicked_buffers[buf] = true
  watch_clicks()
  vim.api.nvim_create_autocmd("BufWipeout", {
    group = require("lsg").group,
    buffer = buf,
    once = true,
    callback = function()
      clicked_buffers[buf] = nil
    end,
  })
  local group = require("lsg").group
  vim.api.nvim_create_autocmd("LspRequest", {
    group = group,
    buffer = buf,
    callback = function(event)
      local request = event.data.request
      if event.data.client_id ~= client.id or request.method ~= "textDocument/foldingRange" then
        return
      end
      local id = event.data.request_id
      if request.type == "pending" then
        asked[id] = vim.lsp.util.buf_versions[buf]
      elseif request.type == "complete" or request.type == "cancel" then
        if request.type == "complete" then
          answered[buf] = asked[id]
          -- Neovim's handler for the answer runs after this event, so look on the next loop.
          vim.schedule(function()
            if vim.api.nvim_buf_is_valid(buf) then
              close_collapsed(buf)
            end
          end)
        end
        asked[id] = nil
      end
    end,
  })
  vim.api.nvim_create_autocmd("BufReadPost", {
    group = group,
    buffer = buf,
    callback = function()
      -- Reading the file again sets the buffer's version back to 0, so the last answer no longer
      -- says whether the folds match the text.
      answered[buf] = nil
      queue_close_collapsed(buf, vim.fn.win_findbuf(buf))
    end,
  })
  vim.api.nvim_create_autocmd("BufWinEnter", {
    group = group,
    buffer = buf,
    callback = function()
      local win = vim.api.nvim_get_current_win()
      local shown = vim.w[win].lsg_folded or {}
      if not shown[tostring(buf)] then
        shown[tostring(buf)] = true
        vim.w[win].lsg_folded = shown
        queue_close_collapsed(buf, { win })
      end
    end,
  })
  for _, win in ipairs(vim.fn.win_findbuf(buf)) do
    local shown = vim.w[win].lsg_folded or {}
    shown[tostring(buf)] = true
    vim.w[win].lsg_folded = shown
  end
  queue_close_collapsed(buf, vim.fn.win_findbuf(buf))
  for _, spec in ipairs(M.keys) do
    local key, desc = spec[1], spec[2]
    require("lsg.keymap").set("n", key, function()
      local count = vim.v.count > 0 and tostring(vim.v.count) or ""
      wait_for_folds(buf)
      local before, cursor = M.snapshot(buf), vim.api.nvim_win_get_cursor(0)[1]
      local ok, err = pcall(vim.cmd.normal, { count .. key, bang = true })
      if not ok then
        vim.api.nvim_echo({ { (tostring(err):gsub("^.-(E%d+:)", "%1")), "ErrorMsg" } }, true, {})
        return
      end
      M.reconcile(buf, M.targets(buf, key, before, cursor))
      require("lsg.zoom").close_outside(vim.api.nvim_get_current_win())
    end, { buffer = buf, desc = desc })
  end
end

return M
