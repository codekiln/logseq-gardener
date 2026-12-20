-- Write a fold changed in Neovim back to the page, as Logseq does: a block with children whose fold
-- is closed gets `collapsed:: true`, and one whose fold is open loses it. Neovim has no event for a
-- fold change, so the fold keys are wrapped in the buffer; a click in the fold column is not seen.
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
  for k = #blocks, 1, -1 do
    local block = blocks[k]
    local closed = vim.fn.foldclosed(block.lnum)
    if vim.fn.foldlevel(block.lnum) > 0 and (closed == block.lnum or closed == -1) then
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

---@param client vim.lsp.Client
---@param buf integer
function M.attach(client, buf)
  answered[buf] = nil
  vim.api.nvim_create_autocmd("LspRequest", {
    group = require("lsg").group,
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
        end
        asked[id] = nil
      end
    end,
  })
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
    end, { buffer = buf, desc = desc })
  end
end

return M
