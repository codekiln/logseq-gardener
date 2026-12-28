-- Write a fold changed in Neovim back to the page, as Logseq does: a block with children whose fold
-- is closed gets `collapsed:: true`, and one whose fold is open loses it. Neovim has no event for a
-- fold change, so the fold keys are wrapped in the buffer, and a click in the fold column is
-- noticed when the mouse button comes up.
local M = {}

-- The keys that open or close folds, each run as Neovim's own command with its count. Each
-- description starts with what the key does, so a person can tell the keys apart in which-key's
-- `z` popup and the keymaps picker, even when the popup or the picker cuts the description short.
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
      found[#found + 1] = block
    end
  end
  return found
end

-- Make each block with children agree with its fold in the current window. A block inside a closed
-- fold of its parent shows no fold of its own, and a block has no fold before the server's first
-- folding answer, so either keeps its line. The edits run from the bottom, so the line numbers
-- above them stay right.
function M.reconcile(buf)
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
    local mine = not zoom.owns(win, block.lnum)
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
local release = vim.keycode("<LeftRelease>")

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
  vim.api.nvim_win_call(win, function()
    M.reconcile(buf)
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
    if typed == release or key == release then
      -- Run after Neovim has handled the click, outside the key handler, where edits are allowed.
      vim.schedule(on_release)
    end
  end, vim.api.nvim_create_namespace("lsg.fold.click"))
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
    vim.keymap.set("n", key, function()
      local count = vim.v.count > 0 and tostring(vim.v.count) or ""
      wait_for_folds(buf)
      local ok, err = pcall(vim.cmd.normal, { count .. key, bang = true })
      if not ok then
        vim.api.nvim_echo({ { (tostring(err):gsub("^.-(E%d+:)", "%1")), "ErrorMsg" } }, true, {})
        return
      end
      M.reconcile(buf)
      require("lsg.zoom").close_outside(vim.api.nvim_get_current_win())
    end, { buffer = buf, desc = desc })
  end
end

return M
